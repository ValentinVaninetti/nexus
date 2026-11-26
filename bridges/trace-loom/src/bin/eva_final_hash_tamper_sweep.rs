use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "eva_final_hash_tamper_sweep",
    version,
    about = "Audit detection of tampered EVA final-report hash bindings"
)]
struct Cli {
    #[arg(long)]
    runs: Option<PathBuf>,
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Clone)]
struct Audit {
    pass: bool,
    items: u64,
    passed: u64,
    failed_labels: Vec<String>,
}

enum Mutation {
    MeasuredAll(&'static str, &'static str),
    FinalAppend,
    VersionAppend,
    Runs(&'static str, &'static str, &'static str),
    FinalDelete,
    Source,
}

struct Target {
    label: &'static str,
    mutation: Mutation,
    expected: &'static [&'static str],
}

const SOURCE: &str = "second_world_memory_transfer.txt";
const REPORT: &str = "eva_final_hash_tamper_sweep.txt";
const MEMORY: &str = "eva_final_hash_tamper_sweep_memory.txt";
const SCRATCH: &str = "eva_final_hash_tamper_sweep_runs";
const BRIDGE: &str = "/home/valentin/lab/nexus/bridges/trace-loom";
const MEASURED: &str = "MEASURED.md";
const FINAL_REPORT: &str = "eva_final_report.txt";
const FINAL_MEMORY: &str = "eva_final_report_memory.txt";
const VERSION_PREFIX: &str = "eva_final_report_v";
const HISTORY_VERSIONS: &[u64] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45,
];
const HISTORY_1: &str = "ea422016c523729af3e813383fb7499f8b3b7db3b66821069afc22a9a2882184";
const HISTORY_2: &str = "6a0a36d7239cd4774537aefedecc29c38d9fcf60ebb5c8e41ec64d1efb0ee23a";
const HISTORY_3: &str = "8f9cdb1ee071ca98490cbd14f3738bb97c2bf87c74ff70e1c0f94889ef08f837";
const HISTORY_4: &str = "69114f2c3211b757d299c868b4f8385a24591a9027f3faff0425f9e3042f6cb9";
const HISTORY_5: &str = "c301b0a0f9b95c41d7e7e028f5cea4430d9b687284533244f439b2c1b0018d03";
const HISTORY_6: &str = "41ea728ad939696516fea0b24c0c2f252a32c3f79247211f47b6b446b294e991";
const HISTORY_7: &str = "addc5b3c7dadc299a80240ea3c005b092f2d4553fd843e81f8cf913401ead869";
const HISTORY_8: &str = "9a90790e5b54b2b65e46d0bfedfd82b0cb186e93efb487b2f4d3758fa24f8032";
const HISTORY_9: &str = "33afea2818ff600768af4f62f3a940d98ec90f3948013d1ca9d673ac206da0e2";
const HISTORY_10: &str = "c806daa80eb6397b62a3d38795a02eaab78cddaf9c3c370efe574a2cb20ca49f";
const HISTORY_11: &str = "be3c5359e1d77c6e1beaf4ab46c3226653b6f568d9f14d9dc8c0c463963dcf88";
const HISTORY_12: &str = "926d033ca648eb52b3c8b4c07adcb24e44f0e2fe761adc4f8232ffdcd4215294";
const HISTORY_13: &str = "af460027a046c2e3f639761fc18b46134905d4cd3a1d639d8a06b574fd6e3d4c";
const HISTORY_14: &str = "01d355fad4542fdd3483c2e1c20bd643aba4e9126456b81eaa150b43ffdb84d8";
const HISTORY_15: &str = "e1a94b318893dd062f0ecc26ede7c19e3ecb6bd0f0231852e3e1e2d2731e72c3";
const HISTORY_16: &str = "0716269743939979ea74c84669d3f695dd018238b0b80faf45c805e8ef4b9037";
const HISTORY_17: &str = "3fd0109434fdee3e15f7f7f6b9b239d476b9a5d2b84578c3b3d70cb8ea5bc7c0";
const HISTORY_18: &str = "21ae04a20fbcfb927a746e794ea2fa0f23141feb550b4c8a9ca60af39bfd7cad";
const HISTORY_19: &str = "c1065701c252a15822bb420837b79a711dc078aa45b0871bf16a43813cd1182b";
const HISTORY_20: &str = "2b5c165958ebcf1d609270063a0f3aa7ff4fe9d88d160e29f3a19faa129e7727";
const HISTORY_21: &str = "03622c778c3bd762bdf742a10b755ed89ea6b5a037f3af0348497101b238e4d3";
const HISTORY_22: &str = "08ea96e4ea6bfbf97461036a649761af6e332c0ea816da5672b3e047ad12f8da";
const HISTORY_23: &str = "f3acbe40d0987e6c6e8b962961c3ecbb50395ba7fab8d83c328d2e4c87ec05e5";
const HISTORY_24: &str = "59a0a1650ef8f124b5645ca87d7cc0e07aa353feaaef074a5dab7454b419c49a";
const HISTORY_25: &str = "da692a669f9c9f40a3ca83bf58bb8903f4920d0b95c62a20fcff66716d722e64";
const HISTORY_26: &str = "c11fa3e041816b417dc27a5634a3958d6ca850849c1acc6f57185cd949337aa1";
const HISTORY_27: &str = "8e3709286eafb508cb0fef2a169bf9ca2fecb5cb99224650269e06c93e9e892e";
const HISTORY_28: &str = "73c877792ba6019c248178297aac6b48484fc1edc6f15b962ec39398567e3193";
const HISTORY_29: &str = "6e1fc244ea6c31eedee2a10463b3ea7c741257b96a5e751b37093f8b474d712b";
const HISTORY_30: &str = "9dbfecce02ace4368fa5ccaf1d034ac7c7842c964a5206273c634b3653f0c8cc";
const HISTORY_31: &str = "6c75656a701651e56bcf4ac19e6175fc31617d5b58ba3d4e1b16d1e5c654d755";
const HISTORY_32: &str = "3a28ab71af0c0f9c23f88ef0c349dd62c5d8a564e7c5d524b36bb1257d6c9271";
const HISTORY_33: &str = "537b3dbb9d8f75db1b24ed3e8bc641b155db91ffe1ddc3d346b849f496712c1b";
const HISTORY_34: &str = "1ca89bf0d9b7bf3d6ca392d81a9e9128899e7d1ae37d9f0a7a87aeec4260d0a1";
const HISTORY_35: &str = "be3a7f4a6cb86dc91674d6293c9b7d98993724a001f4137627cd76abbbde7d77";
const HISTORY_36: &str = "6785e8691302be25a6c005f11bd8216b24344d9a3e852e1eac013b4366981f38";
const HISTORY_37: &str = "931f6d448bc2c843b3c79d0dcd9af173378bf66b11b07b3a08218a11388ba949";
const HISTORY_38: &str = "fb53d439942542a68a3c38f7ff5a933b70b949783f446c12d3f47acfe6d8043e";
const HISTORY_39: &str = "cb774298b87858dc682e0e2c608b7388ecb1220b7633efd746ec15ecbed96365";
const HISTORY_40: &str = "c6119426173608be63d7afef83d75920b0b70fcc23320b0d2ab980e54786daf5";
const HISTORY_41: &str = "1987b1be0c6a0b66a4844a5140942224ee94cb93aa84269a8cb44e2dae0a6015";
const HISTORY_42: &str = "e80e9609f862c640eb779eb3e9703e2cd55ff2e1168d71c06e737187b0cc371c";
const HISTORY_43: &str = "3fa4b084aa1e3fca94b9648c4d7f2dfdc9c9be013e794235469026727d09fbbb";
const HISTORY_44: &str = "c5aab9e4d65fc125abbc9ff76b507c25851f2aad47f74c728e961e46eb738b86";
const HISTORY_45: &str = "7044c536103e1cabcb7519d06da568c36b726fa98c8ac5dfbd7ebd6cbc887d4d";
const PINNED_HASH: &str = "27b718c7f4e22fa45bcda6b7a94226fdc6ccc53db4710d06d042a1a223729dc0";

fn find_runs(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    for path in [
        PathBuf::from("../../runs"),
        PathBuf::from("runs"),
        PathBuf::from("."),
    ] {
        if path.join(SOURCE).exists() {
            return path;
        }
    }
    let mut bases = Vec::new();
    if let Ok(current) = env::current_dir() {
        bases.push(current);
    }
    if let Ok(executable) = env::current_exe() {
        if let Some(parent) = executable.parent() {
            bases.push(parent.to_path_buf());
        }
    }
    for base in bases {
        let mut current = Some(base);
        while let Some(path) = current {
            let runs = path.join("runs");
            if runs.join(SOURCE).exists() {
                return runs;
            }
            current = path.parent().map(Path::to_path_buf);
        }
    }
    PathBuf::from("../../runs")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn sha256(path: &Path) -> String {
    Command::new("sha256sum")
        .arg(path)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .split_whitespace()
                .next()
                .map(str::to_string)
        })
        .unwrap_or_default()
}

fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn load_count(path: &Path) -> u64 {
    read(path)
        .lines()
        .find_map(|line| line.strip_prefix("runs "))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

fn version_from(runs: &Path) -> u64 {
    load_count(&runs.join(FINAL_MEMORY))
}

fn version_path(runs: &Path, version: u64) -> PathBuf {
    runs.join(format!("{}{}.txt", VERSION_PREFIX, version))
}

fn targets() -> Vec<Target> {
    vec![
        Target {
            label: "measured:pin",
            mutation: Mutation::MeasuredAll(
                PINNED_HASH,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["canonical_hash"],
        },
        Target {
            label: "history:v1",
            mutation: Mutation::MeasuredAll(
                HISTORY_1,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v1"],
        },
        Target {
            label: "history:v2",
            mutation: Mutation::MeasuredAll(
                HISTORY_2,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v2"],
        },
        Target {
            label: "history:v3",
            mutation: Mutation::MeasuredAll(
                HISTORY_3,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v3"],
        },
        Target {
            label: "history:v4",
            mutation: Mutation::MeasuredAll(
                HISTORY_4,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v4"],
        },
        Target {
            label: "history:v5",
            mutation: Mutation::MeasuredAll(
                HISTORY_5,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v5"],
        },
        Target {
            label: "history:v6",
            mutation: Mutation::MeasuredAll(
                HISTORY_6,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v6"],
        },
        Target {
            label: "history:v7",
            mutation: Mutation::MeasuredAll(
                HISTORY_7,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v7"],
        },
        Target {
            label: "history:v8",
            mutation: Mutation::MeasuredAll(
                HISTORY_8,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v8"],
        },
        Target {
            label: "history:v9",
            mutation: Mutation::MeasuredAll(
                HISTORY_9,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v9"],
        },
        Target {
            label: "history:v10",
            mutation: Mutation::MeasuredAll(
                HISTORY_10,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v10"],
        },
        Target {
            label: "history:v11",
            mutation: Mutation::MeasuredAll(
                HISTORY_11,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v11"],
        },
        Target {
            label: "history:v12",
            mutation: Mutation::MeasuredAll(
                HISTORY_12,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v12"],
        },
        Target {
            label: "history:v13",
            mutation: Mutation::MeasuredAll(
                HISTORY_13,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v13"],
        },
        Target {
            label: "history:v14",
            mutation: Mutation::MeasuredAll(
                HISTORY_14,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v14"],
        },
        Target {
            label: "history:v15",
            mutation: Mutation::MeasuredAll(
                HISTORY_15,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v15"],
        },
        Target {
            label: "history:v16",
            mutation: Mutation::MeasuredAll(
                HISTORY_16,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v16"],
        },
        Target {
            label: "history:v17",
            mutation: Mutation::MeasuredAll(
                HISTORY_17,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v17"],
        },
        Target {
            label: "history:v18",
            mutation: Mutation::MeasuredAll(
                HISTORY_18,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v18"],
        },
        Target {
            label: "history:v19",
            mutation: Mutation::MeasuredAll(
                HISTORY_19,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v19"],
        },
        Target {
            label: "history:v20",
            mutation: Mutation::MeasuredAll(
                HISTORY_20,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v20"],
        },
        Target {
            label: "history:v21",
            mutation: Mutation::MeasuredAll(
                HISTORY_21,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v21"],
        },
        Target {
            label: "history:v22",
            mutation: Mutation::MeasuredAll(
                HISTORY_22,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v22"],
        },
        Target {
            label: "history:v23",
            mutation: Mutation::MeasuredAll(
                HISTORY_23,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v23"],
        },
        Target {
            label: "history:v24",
            mutation: Mutation::MeasuredAll(
                HISTORY_24,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v24"],
        },
        Target {
            label: "history:v25",
            mutation: Mutation::MeasuredAll(
                HISTORY_25,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v25"],
        },
        Target {
            label: "history:v26",
            mutation: Mutation::MeasuredAll(
                HISTORY_26,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v26"],
        },
        Target {
            label: "history:v27",
            mutation: Mutation::MeasuredAll(
                HISTORY_27,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v27"],
        },
        Target {
            label: "history:v28",
            mutation: Mutation::MeasuredAll(
                HISTORY_28,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v28"],
        },
        Target {
            label: "history:v29",
            mutation: Mutation::MeasuredAll(
                HISTORY_29,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v29"],
        },
        Target {
            label: "history:v30",
            mutation: Mutation::MeasuredAll(
                HISTORY_30,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v30"],
        },
        Target {
            label: "history:v31",
            mutation: Mutation::MeasuredAll(
                HISTORY_31,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v31"],
        },
        Target {
            label: "history:v32",
            mutation: Mutation::MeasuredAll(
                HISTORY_32,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v32"],
        },
        Target {
            label: "history:v33",
            mutation: Mutation::MeasuredAll(
                HISTORY_33,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v33"],
        },
        Target {
            label: "history:v34",
            mutation: Mutation::MeasuredAll(
                HISTORY_34,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v34"],
        },
        Target {
            label: "history:v35",
            mutation: Mutation::MeasuredAll(
                HISTORY_35,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v35"],
        },
        Target {
            label: "history:v36",
            mutation: Mutation::MeasuredAll(
                HISTORY_36,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v36"],
        },
        Target {
            label: "history:v37",
            mutation: Mutation::MeasuredAll(
                HISTORY_37,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v37"],
        },
        Target {
            label: "history:v38",
            mutation: Mutation::MeasuredAll(
                HISTORY_38,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v38"],
        },
        Target {
            label: "history:v39",
            mutation: Mutation::MeasuredAll(
                HISTORY_39,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v39"],
        },
        Target {
            label: "history:v40",
            mutation: Mutation::MeasuredAll(
                HISTORY_40,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v40"],
        },
        Target {
            label: "history:v41",
            mutation: Mutation::MeasuredAll(
                HISTORY_41,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v41"],
        },
        Target {
            label: "history:v42",
            mutation: Mutation::MeasuredAll(
                HISTORY_42,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v42"],
        },
        Target {
            label: "history:v43",
            mutation: Mutation::MeasuredAll(
                HISTORY_43,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v43"],
        },
        Target {
            label: "history:v44",
            mutation: Mutation::MeasuredAll(
                HISTORY_44,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v44"],
        },
        Target {
            label: "history:v45",
            mutation: Mutation::MeasuredAll(
                HISTORY_45,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            expected: &["history_v45"],
        },
        Target {
            label: "final:content",
            mutation: Mutation::FinalAppend,
            expected: &["canonical_hash", "version_hash"],
        },
        Target {
            label: "version:content",
            mutation: Mutation::VersionAppend,
            expected: &["version_hash"],
        },
        Target {
            label: "memory:runs",
            mutation: Mutation::Runs(FINAL_MEMORY, "runs 46", "runs 999"),
            expected: &[
                "versioned_exists",
                "version_hash",
                "memory_version",
                "phase_marker",
            ],
        },
        Target {
            label: "memory:phase",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_phase 148", "last_phase 99"),
            expected: &["memory_phase"],
        },
        Target {
            label: "memory:last_ok",
            mutation: Mutation::Runs(FINAL_MEMORY, "last_ok true", "last_ok false"),
            expected: &["memory_durable"],
        },
        Target {
            label: "final:missing",
            mutation: Mutation::FinalDelete,
            expected: &[
                "report_exists",
                "canonical_hash",
                "version_hash",
                "memory_phase",
                "phase_marker",
            ],
        },
        Target {
            label: "source:source_hash",
            mutation: Mutation::Source,
            expected: &["source_hash"],
        },
    ]
}

fn copy_tree(runs: &Path, root: &Path, scratch: &Path) {
    fs::remove_dir_all(scratch).ok();
    fs::create_dir_all(scratch.join("runs")).ok();
    fs::create_dir_all(scratch.join("root")).ok();
    for name in [SOURCE, FINAL_REPORT, FINAL_MEMORY] {
        let source = runs.join(name);
        if source.exists() {
            fs::copy(&source, scratch.join("runs").join(name)).ok();
        }
    }
    for version in HISTORY_VERSIONS {
        let versioned = version_path(runs, *version);
        if versioned.exists() {
            fs::copy(
                versioned,
                scratch
                    .join("runs")
                    .join(format!("{}{}.txt", VERSION_PREFIX, version)),
            )
            .ok();
        }
    }
    let latest = version_from(runs);
    let latest_path = version_path(runs, latest);
    if latest_path.exists() {
        fs::copy(
            latest_path,
            scratch
                .join("runs")
                .join(format!("{}{}.txt", VERSION_PREFIX, latest)),
        )
        .ok();
    }
    let measured = root.join(MEASURED);
    if measured.exists() {
        fs::copy(measured, scratch.join("root").join(MEASURED)).ok();
    }
}

fn change_text(path: &Path, from: &str, to: &str) -> bool {
    let original = read(path);
    if !original.contains(from) {
        return false;
    }
    let mutated = original.replacen(from, to, 1);
    let changed = mutated != original;
    fs::write(path, mutated).is_ok() && changed
}

fn append_text(path: &Path, value: &str) -> bool {
    let original = read(path);
    fs::write(path, format!("{}{}", original, value)).is_ok()
}

fn apply(mutation: &Mutation, scratch: &Path) -> bool {
    let runs = scratch.join("runs");
    match mutation {
        Mutation::MeasuredAll(from, to) => {
            let path = scratch.join("root").join(MEASURED);
            let original = read(&path);
            let mutated = original.replace(from, to);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
        Mutation::FinalAppend => append_text(&runs.join(FINAL_REPORT), "\ntampered\n"),
        Mutation::VersionAppend => {
            let version = version_from(&runs);
            append_text(&version_path(&runs, version), "\ntampered\n")
        }
        Mutation::Runs(name, from, to) => change_text(&runs.join(name), from, to),
        Mutation::FinalDelete => fs::remove_file(runs.join(FINAL_REPORT)).is_ok(),
        Mutation::Source => {
            let path = runs.join(SOURCE);
            let original = read(&path);
            let first = original.chars().next().unwrap_or('x');
            let replacement = if first == 'x' { 'y' } else { 'x' };
            let mutated = format!("{}{}", replacement, &original[first.len_utf8()..]);
            let changed = mutated != original;
            fs::write(path, mutated).is_ok() && changed
        }
    }
}

fn run_audit(scratch: &Path) -> Audit {
    let runs_arg = scratch.join("runs").to_string_lossy().to_string();
    let root_arg = scratch.join("root").to_string_lossy().to_string();
    let final_arg = scratch
        .join("runs")
        .join(FINAL_REPORT)
        .to_string_lossy()
        .to_string();
    let output = match Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "eva_final_hash_audit",
            "--",
            "--runs",
            &runs_arg,
            "--root",
            &root_arg,
            "--final-report",
            &final_arg,
            "--no-write",
        ])
        .current_dir(BRIDGE)
        .output()
    {
        Ok(output) => format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        Err(error) => error.to_string(),
    };
    let pass = output.lines().any(|line| line == "VERDICT: PASS");
    let mut items = 0;
    let mut passed = 0;
    for line in output.lines() {
        let Some(value) = line.strip_prefix("items=") else {
            continue;
        };
        items = value
            .split_whitespace()
            .next()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        passed = value
            .split_whitespace()
            .nth(1)
            .and_then(|value| value.strip_prefix("passed="))
            .and_then(|value| value.split('/').next())
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
    }
    let failed_labels = output
        .lines()
        .filter(|line| line.starts_with("item=") && line.contains("pass=false"))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|token| token.strip_prefix("item="))
        .map(str::to_string)
        .collect();
    Audit {
        pass,
        items,
        passed,
        failed_labels,
    }
}

fn protected_paths(runs: &Path, root: &Path) -> Vec<PathBuf> {
    let mut paths = vec![
        runs.join(SOURCE),
        runs.join(FINAL_REPORT),
        runs.join(FINAL_MEMORY),
        version_path(runs, version_from(runs)),
        root.join(MEASURED),
    ];
    paths.extend(
        HISTORY_VERSIONS
            .iter()
            .map(|version| version_path(runs, *version)),
    );
    paths
}

fn snapshot(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| format!("{}={}", path.display(), sha256(path)))
        .collect()
}

fn main() {
    let cli = Cli::parse();
    let runs = find_runs(cli.runs);
    let runs = fs::canonicalize(&runs).unwrap_or(runs);
    let root = cli.root.unwrap_or_else(|| {
        runs.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| runs.clone())
    });
    let root = fs::canonicalize(&root).unwrap_or(root);
    let scratch = runs.join(SCRATCH);
    let protected = protected_paths(&runs, &root);
    let before = snapshot(&protected);
    copy_tree(&runs, &root, &scratch);
    let baseline = run_audit(&scratch);
    let all_targets = targets();
    let mut rejected = Vec::new();
    let mut missed = Vec::new();
    for target in &all_targets {
        copy_tree(&runs, &root, &scratch);
        let changed = apply(&target.mutation, &scratch);
        let output = run_audit(&scratch);
        let actual: BTreeSet<String> = output.failed_labels.into_iter().collect();
        let expected: BTreeSet<String> = target
            .expected
            .iter()
            .map(|label| label.to_string())
            .collect();
        if changed && !output.pass && actual == expected {
            rejected.push(target.label.to_string());
        } else {
            missed.push(format!(
                "{}:changed={}:actual={}",
                target.label,
                changed,
                if actual.is_empty() {
                    "none".to_string()
                } else {
                    actual.into_iter().collect::<Vec<_>>().join(",")
                }
            ));
        }
    }
    copy_tree(&runs, &root, &scratch);
    let restored = run_audit(&scratch);
    let after = snapshot(&protected);
    let real_unchanged = before == after;
    let ok = baseline.pass
        && baseline.items == 56
        && baseline.passed == 56
        && rejected.len() == all_targets.len()
        && missed.is_empty()
        && restored.pass
        && restored.items == 56
        && restored.passed == 56
        && real_unchanged;
    let report_text = format!(
        "=== EVA final hash tamper sweep ===\nbaseline_pass={} baseline_items={} baseline_passed={} swept={} rejected={} missed={} restored_pass={} restored_items={} restored_passed={} real_evidence_unchanged={}\nmissed_labels={}\nCAPABILITY: {}\nVERDICT: {}\n",
        baseline.pass,
        baseline.items,
        baseline.passed,
        all_targets.len(),
        rejected.len(),
        missed.len(),
        restored.pass,
        restored.items,
        restored.passed,
        real_unchanged,
        missed.join(","),
        if ok { "PASS" } else { "FAIL" },
        if ok { "PASS" } else { "FAIL" }
    );
    fs::write(runs.join(REPORT), &report_text).ok();
    let memory_path = runs.join(MEMORY);
    let run = load_count(&memory_path) + 1;
    fs::write(
        runs.join(format!("eva_final_hash_tamper_sweep_report_v{}.txt", run)),
        &report_text,
    )
    .ok();
    fs::write(
        &memory_path,
        format!("runs {}\nlast_ok {}\nlast_epoch {}\n", run, ok, epoch()),
    )
    .ok();
    print!("{}", report_text);
}
