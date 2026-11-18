use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 1200;
const BLOCK: usize = 45;
#[derive(Clone, Copy)]
struct Note {
    when: u64,
    light: f64,
    warmth: f64,
    sound: f64,
}
fn part_of_day(minute: u64) -> usize {
    ((minute / 240) % (PARTS as u64)) as usize
}
fn asked_about(_m: u64, key: u64) -> Room {
    ROOMS[key as usize % ROOMS.len()]
}
fn view(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> Vec<f64> {
    vec![
        daylight,
        outside,
        note.light,
        note.warmth,
        note.sound,
        (minute - note.when) as f64,
        here.index() as f64,
    ]
}
fn regime(minute: u64) -> f64 {
    ((minute / 240) % (PARTS as u64)) as f64
}
fn rnd(x: &mut u64) -> f64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    ((*x as f64) / (u64::MAX as f64)) * 2.0 - 1.0
}
fn load_crystal_pool() -> Vec<usize> {
    if let Ok(s) = fs::read_to_string(Path::new("../../runs/trace_crystals.json")) {
        let mut ids = Vec::new();
        let mut depth = 0i32;
        let mut in_item = false;
        let mut steps = 0usize;
        let mut idx = 0usize;
        for ch in s.chars() {
            if ch == '[' {
                depth += 1;
                if depth == 2 {
                    in_item = true;
                    steps = 0;
                }
                if depth == 3 && in_item {
                    steps += 1;
                }
            } else if ch == ']' {
                if depth == 2 && in_item {
                    ids.push(idx * 7 + steps.min(6));
                    idx += 1;
                    in_item = false;
                }
                depth -= 1;
            }
        }
        if !ids.is_empty() {
            return ids;
        }
    }
    (0..92).map(|i| i * 7 + 3).collect()
}
#[derive(Clone)]
struct Genome {
    ops: Vec<usize>,
    w: [f64; COUNT],
    stepw: [f64; COUNT],
}
fn g0(pool: &[usize]) -> Genome {
    let mut ops = Vec::new();
    for i in (0..pool.len())
        .step_by(9.max(pool.len() / 10).max(1))
        .take(10)
    {
        ops.push(pool[i]);
    }
    Genome {
        ops,
        w: [0.0; COUNT],
        stepw: [0.0; COUNT],
    }
}
fn g_rnd(pool: &[usize], seed: u64) -> Genome {
    let mut x = seed ^ 0xA551;
    let mut ops = Vec::new();
    let k = 8 + ((rnd(&mut x) * 0.5 + 0.5) * 6.0) as usize;
    for _ in 0..k {
        ops.push(pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()]);
    }
    let mut w = [0.0; COUNT];
    let mut sw = [0.0; COUNT];
    for i in 0..COUNT {
        w[i] = rnd(&mut x) * 6.0;
        sw[i] = rnd(&mut x) * 2.5;
    }
    Genome { ops, w, stepw: sw }
}
fn g_mut(b: &Genome, pool: &[usize], seed: u64) -> Genome {
    let mut x = seed ^ 0xC3D3;
    let mut g = b.clone();
    if !g.ops.is_empty() {
        let i = ((rnd(&mut x) * 0.5 + 0.5) * (g.ops.len() as f64)) as usize % g.ops.len();
        if rnd(&mut x) > 0.4 {
            g.ops[i] =
                pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()];
        } else {
            g.ops.remove(i);
        }
    }
    if rnd(&mut x) > 0.3 && g.ops.len() < 16 {
        g.ops
            .push(pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()]);
    }
    for i in 0..COUNT {
        g.w[i] = (g.w[i] + rnd(&mut x) * 1.4).clamp(-12.0, 12.0);
        g.stepw[i] = (g.stepw[i] + rnd(&mut x) * 0.9).clamp(-5.0, 5.0);
    }
    g
}

fn op_for_block(g: &Genome, block: usize, here: usize) -> usize {
    if g.ops.is_empty() {
        return 0;
    }
    let sig = (block as u64)
        .wrapping_mul(2654435761)
        .wrapping_add((here as u64).wrapping_mul(1315423911));
    (sig as usize) % g.ops.len()
}
fn arbiter_bias(
    g: &Genome,
    room: Room,
    block: usize,
    here: usize,
    op_i: usize,
    last_visit: &[u64; COUNT],
    visit_ct: &[usize; COUNT],
    recent: &VecDeque<usize>,
) -> f64 {
    if g.ops.is_empty() {
        return 0.0;
    }
    let op = g.ops[op_i % g.ops.len()];
    let r = room.index();

    let sig = (block as u64)
        .wrapping_mul(1000000009)
        .wrapping_add((r as u64).wrapping_mul(1315423911))
        .wrapping_add((op as u64).wrapping_mul(2654435761))
        .wrapping_add((here as u64) * 97);
    let opv = ((sig % 2000) as f64) / 1000.0 - 1.0;
    let phase = ((block as f64) * 0.7 + r as f64 * 1.1).sin() * g.stepw[r];

    let novelty = ((block * BLOCK) as u64).saturating_sub(last_visit[r]) as f64 / 120.0;
    let recent_pen = recent.iter().filter(|&&x| x == r).count() as f64 * 1.5;
    let total_v: usize = visit_ct.iter().copied().sum::<usize>().max(1);
    let share = visit_ct[r] as f64 / total_v as f64;
    let over_pen = if share > (1.0 / COUNT as f64) * 1.25 {
        (share * COUNT as f64 - 1.25) * 4.0
    } else {
        0.0
    };
    (g.w[r] + opv * 1.9 + phase + novelty.min(12.0) * 1.1 - recent_pen - over_pen) * 0.09
}
struct Episode {
    visits: [usize; COUNT],
    trans: [u32; COUNT * COUNT],
    act_rate: f64,
    cons_rate: f64,
    surprise_rate: f64,
    info_gain: f64,
    regime_stability: f64,
}
fn run_episode(seed: u64, g: &Genome, use_self: bool) -> Episode {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut last_visit = [0u64; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let mut visits = [0usize; COUNT];
    let mut recent: VecDeque<usize> = VecDeque::with_capacity(16);
    let mut trans = [0u32; COUNT * COUNT];

    let mut table: HashMap<u64, [f32; COUNT]> = HashMap::new();
    let mut fallback = vec![[0.0f32; COUNT]; COUNT * PARTS];
    let mut a_ok = 0u64;
    let mut a_tot = 0u64;
    let mut c_ok = 0u64;
    let mut c_tot = 0u64;
    let mut surp = 0u64;
    let mut cons_sum = vec![0.0f64; COUNT * COUNT * PARTS];
    let mut cons_n = vec![0u32; COUNT * COUNT * PARTS];
    let mut info_gain = 0.0f64;
    let mut prev_ent = 0.0f64;
    let mut same_regime = 0usize;
    let mut regime_tot = 0usize;
    let mut prev_action: Option<usize> = None;
    for step in 0..STEPS {
        let block = step / BLOCK;
        world.step();
        let seen = world.seen_from(here);
        notes[here.index()] = Some(Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
        });
        last_visit[here.index()] = step as u64;
        visits[here.index()] += 1;
        if step % 5 == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        lived.push((
                            view(world.minute, seen.daylight, seen.outside, note, about),
                            world.seen_from(about).light,
                        ));
                    }
                }
            }
        }
        if probe.is_none() && lived.len() >= 64 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
            lived.clear();
        } else if probe.is_some() && lived.len() >= 32 {
            if let Some(_p) = probe.take() {
                probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
            }
            lived.clear();
        }
        let pod = part_of_day(world.minute);
        let mut dom = 0usize;
        let mut dv = -1.0;
        for r in 0..COUNT {
            if asked_count[r] > dv {
                dv = asked_count[r];
                dom = r;
            }
        }
        let op_i = op_for_block(g, block, here.index());

        let op = if g.ops.is_empty() {
            0
        } else {
            g.ops[op_i % g.ops.len()]
        };
        let sig = (block as u64)
            .wrapping_mul(1000000009)
            .wrapping_add((here.index() as u64).wrapping_mul(1315423911))
            .wrapping_add((op as u64).wrapping_mul(2654435761))
            .wrapping_add((here.index() as u64) * 97);
        let opv = ((sig % 2000) as f64) / 1000.0 - 1.0;
        let opvb = (((opv + 1.0) * 4.0) as u64).min(7);
        let ph = ((block as f64) * 0.7 + here.index() as f64 * 1.1).sin();
        let phb = (((ph + 1.0) * 4.0) as u64).min(7);
        let rep = recent.iter().filter(|&&x| x == here.index()).count().min(3) as u64;
        let tot_v: usize = visits.iter().copied().sum::<usize>().max(1);
        let shb =
            ((visits[here.index()] as f64 / tot_v as f64) * 4.0 * COUNT as f64).min(3.0) as u64;
        let a = op_i as u64 * COUNT as u64 + here.index() as u64;
        let b = a * PARTS as u64 + pod as u64;
        let c = b * COUNT as u64 + dom as u64;
        let d = c * 4 + rep;
        let e = d * 8 + opvb;
        let f = e * 8 + phb;
        let key = f * 4 + shb;
        let fbkey = here.index() * PARTS + pod;
        let pred = match table.get(&key) {
            Some(sc) => {
                let mut b = 0usize;
                let mut bv = -1e9f32;
                for r in 0..COUNT {
                    if sc[r] > bv {
                        bv = sc[r];
                        b = r;
                    }
                }
                b
            }
            None => {
                let sc = &fallback[fbkey];
                let mut b = 0usize;
                let mut bv = -1e9f32;
                for r in 0..COUNT {
                    if sc[r] > bv {
                        bv = sc[r];
                        b = r;
                    }
                }
                if b == here.index() {
                    here.index()
                } else {
                    b
                }
            }
        };

        let mut br = here;
        let mut bs = -1e18;
        let rotting = |r: Room| (world.minute - notes[r.index()].map_or(0, |n| n.when)) as f64;
        for &cand in ROOMS.iter() {
            if cand == here {
                continue;
            }
            let c = cand.index();
            let mut sc = -rotting(cand) * 0.001;
            sc += (asked_when[c][pod] / (asked_count[c] + 1.0)) * 0.1;
            sc -= (regime(world.minute) - (c as f64 / COUNT as f64)).abs() * 0.05;
            if let Some(p) = &probe {
                if let Some(note) = notes[c] {
                    if world.minute - note.when <= HORIZON {
                        sc += p.guess(&view(world.minute, seen.daylight, seen.outside, note, cand))
                            * 0.01;
                    }
                }
            }
            if use_self {
                sc += arbiter_bias(
                    g,
                    cand,
                    block,
                    here.index(),
                    op_i,
                    &last_visit,
                    &visits,
                    &recent,
                );
            }
            if sc > bs {
                bs = sc;
                br = cand;
            }
        }
        if br != here {
            let act_ok = pred == br.index();
            a_tot += 1;
            if act_ok {
                a_ok += 1;
            }

            if let Some(pa) = prev_action {
                if pa == br.index() {
                    same_regime += 1;
                }
            }
            regime_tot += 1;
            let ck = here.index() * COUNT * PARTS + br.index() * PARTS + pod;
            let cn = cons_n[ck];
            let pred_good = if cn == 0 {
                true
            } else {
                (cons_sum[ck] / cn as f64) >= 0.0
            };
            let actual_good = asked_when[br.index()][pod] > 1.0;
            c_tot += 1;
            if pred_good == actual_good {
                c_ok += 1;
            }
            cons_sum[ck] += if actual_good { 1.0 } else { -1.0 };
            cons_n[ck] += 1;
            let surprised = !act_ok;
            if surprised {
                surp += 1;
            }

            {
                let e = table.entry(key).or_insert([0.0f32; COUNT]);
                for v in e.iter_mut() {
                    *v *= 0.985;
                }
                e[br.index()] += 1.0;
            }
            {
                let e = &mut fallback[fbkey];
                for v in e.iter_mut() {
                    *v *= 0.99;
                }
                e[br.index()] += 1.0;
            }
            trans[here.index() * COUNT + br.index()] += 1;
            if recent.len() >= 14 {
                recent.pop_front();
            }
            recent.push_back(br.index());
            prev_action = Some(br.index());
            here = br;
        }
        if step > 0 && step % 200 == 0 {
            let tot = step as f64;
            let mut ent = 0.0;
            for &v in &visits {
                if v > 0 {
                    let p = v as f64 / tot;
                    ent -= p * p.ln();
                }
            }
            info_gain += (ent - prev_ent).max(0.0);
            prev_ent = ent;
        }
    }
    let ar = if a_tot > 0 {
        a_ok as f64 / a_tot as f64
    } else {
        0.0
    };
    let cr = if c_tot > 0 {
        c_ok as f64 / c_tot as f64
    } else {
        0.0
    };
    let sr = if a_tot > 0 {
        surp as f64 / a_tot as f64
    } else {
        1.0
    };
    let rs = if regime_tot > 0 {
        same_regime as f64 / regime_tot as f64
    } else {
        0.0
    };
    Episode {
        visits,
        trans,
        act_rate: ar,
        cons_rate: cr,
        surprise_rate: sr,
        info_gain,
        regime_stability: rs,
    }
}
fn diversity(vis: &[usize; COUNT], tr: &[u32; COUNT * COUNT]) -> (f64, usize, f64) {
    let total: usize = vis.iter().copied().sum::<usize>().max(1);
    let mut ent = 0.0;
    let mut nv = 0usize;
    let mx = *vis.iter().max().unwrap_or(&0) as f64;
    for &v in vis {
        if v > 0 {
            nv += 1;
            let p = v as f64 / total as f64;
            ent -= p * p.ln();
        }
    }
    let top = mx / total as f64;
    let ttot: u32 = tr.iter().copied().sum::<u32>().max(1);
    let mut tent = 0.0;
    let mut tnz = 0usize;
    for &v in tr {
        if v > 0 {
            tnz += 1;
            let p = v as f64 / ttot as f64;
            tent -= p * p.ln();
        }
    }
    let pen = if top > 0.22 {
        (top - 0.22) * 650.0
    } else if nv < 8 {
        (8 - nv) as f64 * 160.0
    } else {
        0.0
    };
    let div = ent / (COUNT as f64).ln().max(1.0) * 26.0
        + (nv as f64) * 10.0
        + tent * 6.0
        + (tnz as f64) * 0.4;
    ((div - pen).max(-200.0), nv, top)
}

fn intrinsic_fitness(ep: &Episode) -> (f64, f64) {
    let (dscore, nv, top) = diversity(&ep.visits, &ep.trans);
    let gate = if nv < 5 {
        -180.0 + (nv as f64) * 20.0
    } else if top > 0.45 {
        -120.0 * (top - 0.45) / 0.55
    } else if nv >= 8 && top <= 0.28 {
        18.0
    } else if nv >= 7 && top <= 0.35 {
        8.0
    } else {
        0.0
    };
    let competence = ep.act_rate * 70.0 + (1.0 - ep.surprise_rate) * 15.0 + ep.cons_rate * 20.0;
    let curiosity = (ep.info_gain * 3.0).min(10.0);
    let d = (dscore * 0.16).clamp(-22.0, 22.0);
    (gate + competence + curiosity + d, nv as f64)
}
fn main() {
    let pool = load_crystal_pool();
    let seeds = [1u64, 42, 123];
    let evals = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337, 2024, 4096];
    let mut out = String::new();
    out.push_str("=== AUTONOMY INTRINSIC (nexus): committed regimes + online self-model (consolidation) + curiosity/competence ===\n");
    out.push_str(&format!("crystal_pool={}. goal=endogenous intrinsic (competence under committed regime + curiosity + diversity). trace opcodes, loom+trace arbiter.\n", pool.len()));
    let mut ba = 0.0;
    let mut bc = 0.0;
    let mut bs = 0.0;
    let mut bd = 0.0;
    let mut bnv = 0.0;
    let mut brs = 0.0;
    for &sd in &evals {
        let ep = run_episode(sd, &g0(&pool), false);
        ba += ep.act_rate;
        bc += ep.cons_rate;
        bs += ep.surprise_rate;
        let (d, nv, _) = diversity(&ep.visits, &ep.trans);
        bd += d;
        bnv += nv as f64;
        brs += ep.regime_stability;
    }
    let n = evals.len() as f64;
    out.push_str(&format!(
        "BASE action={:.3} cons={:.3} surprise={:.3} regime_stab={:.3} div={:.1} rooms={:.1}\n",
        ba / n,
        bc / n,
        bs / n,
        brs / n,
        bd / n,
        bnv / n
    ));
    let mut best = g0(&pool);
    let mut sb = 0.0;
    for &sd in &seeds {
        let (f, _) = intrinsic_fitness(&run_episode(sd, &best, true));
        sb += f;
    }
    let mut bf = sb / seeds.len() as f64;
    for gen in 0..8usize {
        for i in 0..14usize {
            let c = if gen == 0 && i < 6 {
                g_rnd(&pool, 61000 + gen as u64 * 100 + i as u64)
            } else {
                g_mut(&best, &pool, 62000 + gen as u64 * 200 + i as u64 * 17)
            };
            let mut sf = 0.0;
            for &sd in &seeds {
                let (f, _) = intrinsic_fitness(&run_episode(sd, &c, true));
                sf += f;
            }
            let fs = sf / seeds.len() as f64;
            if fs > bf {
                bf = fs;
                best = c;
            }
        }
        let mut ga = 0.0;
        let mut gs = 0.0;
        let mut gr = 0.0;
        let mut gst = 0.0;
        for &sd in &seeds {
            let ep = run_episode(sd, &best, true);
            ga += ep.act_rate;
            gs += ep.surprise_rate;
            gr += ep.info_gain;
            gst += ep.regime_stability;
        }
        out.push_str(&format!(
            "gen{} fit={:.1} act={:.3} surprise={:.3} regime_stab={:.3} infogain={:.2} ops={}\n",
            gen,
            bf,
            ga / 3.0,
            gs / 3.0,
            gst / 3.0,
            gr / 3.0,
            best.ops.len()
        ));
    }
    let mut ea = 0.0;
    let mut ec = 0.0;
    let mut es = 0.0;
    let mut ed = 0.0;
    let mut env = 0.0;
    let mut ers = 0.0;
    let mut stable = 0usize;
    let mut top_sum = 0.0;
    let mut changed = 0usize;
    for &sd in &evals {
        let base = run_episode(sd, &g0(&pool), false);
        let selfe = run_episode(sd, &best, true);
        ea += selfe.act_rate;
        ec += selfe.cons_rate;
        es += selfe.surprise_rate;
        ers += selfe.regime_stability;
        let (d, nv, top) = diversity(&selfe.visits, &selfe.trans);
        ed += d;
        env += nv as f64;
        top_sum += top;
        if base.visits.to_vec() != selfe.visits.to_vec() {
            changed += 1;
        }
        if nv >= 8 && top <= 0.28 {
            stable += 1;
        }
    }
    out.push_str(&format!("EVAL self action={:.3} cons={:.3} surprise={:.3} regime_stab={:.3} div={:.1} rooms={:.1} top={:.0}% stable(>=8,top<=28%)={}/{} diff_vs_base={}/{}\n",ea/n,ec/n,es/n,ers/n,ed/n,env/n,top_sum/n*100.0,stable,evals.len(),changed,evals.len()));
    out.push_str(&format!(
        "DELTA(action)={:+.3} DELTA(surprise)={:+.3} DELTA(regime_stab)={:+.3} DELTA(div)={:+.1}\n",
        ea / n - ba / n,
        es / n - bs / n,
        ers / n - brs / n,
        ed / n - bd / n
    ));
    out.push_str("NOTE: intrinsic endogenous goal (competence under committed regime + curiosity + diversity), online self-model with consolidation. trace crystals=opcodes, loom+trace arbiter. nexus glue. no consciousness.\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let fb=format!("{{\"mode\":\"autonomy-intrinsic\",\"crystal_pool\":{},\"base\":{{\"action\":{:.4},\"surprise\":{:.4},\"regime_stab\":{:.4},\"div\":{:.2},\"rooms\":{:.2}}},\"self\":{{\"action\":{:.4},\"cons\":{:.4},\"surprise\":{:.4},\"regime_stab\":{:.4},\"div\":{:.2},\"rooms\":{:.2},\"top\":{:.3},\"stable\":\"{}/{}\",\"diff\":\"{}/{}\"}},\"ops\":{:?},\"note\":\"intrinsic competence+curiosity+diversity; committed regimes; online self-model; trace opcodes; loom+trace; nexus glue\"}}",
    pool.len(), ba/n,bs/n,brs/n,bd/n,bnv/n, ea/n,ec/n,es/n,ers/n,ed/n,env/n,top_sum/n,stable,evals.len(),changed,evals.len(),best.ops);
    let _ = fs::write(Path::new("../../runs/autonomy_intrinsic.json"), &fb);
    let _ = fs::write(Path::new("../../runs/autonomy_intrinsic.txt"), &out);
    print!("{}", out);
}
