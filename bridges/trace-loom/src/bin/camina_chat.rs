use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn norm(s:&str)->String{ s.to_lowercase().chars().map(|c| match c{ 'á'|'à'|'ä'=>'a','é'|'è'|'ë'=>'e','í'|'ì'|'ï'=>'i','ó'|'ò'|'ö'=>'o','ú'|'ù'|'ü'=>'u','ñ'=>'n',_=>c }).collect() }
fn find_runs()->PathBuf{
  let mut bases:Vec<PathBuf>=Vec::new();
  if let Ok(c)=std::env::current_dir(){ bases.push(c); }
  if let Ok(e)=std::env::current_exe(){ if let Some(d)=e.parent(){ bases.push(d.to_path_buf()); } }
  for b in bases{ let mut cur:Option<PathBuf>=Some(b); while let Some(p)=cur{ let r=p.join("runs"); if r.join("persistent_goals_memory.txt").exists()||r.join("trace_crystals.json").exists(){ return r; } cur=p.parent().map(|x|x.to_path_buf()); } }
  PathBuf::from("../../runs")
}
fn crate_dir()->Option<PathBuf>{
  let e=std::env::current_exe().ok()?; let d=e.parent()?.parent()?.parent()?; if d.join("Cargo.toml").exists(){Some(d.to_path_buf())} else {None}
}
struct State{ runs:u64, stage:u64, visits:[u64;13], goal_metric:String, goal_target:f64, active:usize, aggn:u64, act:f64, cons:f64, surp:f64, top:f64, bytes:u64 }
fn read_state(path:&Path)->State{
  let mut st=State{runs:0,stage:0,visits:[0;13],goal_metric:"coverage".into(),goal_target:1.0,active:0,aggn:0,act:0.0,cons:0.0,surp:0.0,top:0.0,bytes:0};
  if let Ok(s)=fs::read_to_string(path){ st.bytes=s.len() as u64; let mut goals:Vec<(u64,String,f64)>=Vec::new();
    for line in s.lines(){ let t:Vec<&str>=line.split_whitespace().collect(); if t.is_empty(){continue}
      match t[0]{
        "runs"=>st.runs=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
        "stage"=>st.stage=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
        "visits"=>{ for (i,x) in t[1..].iter().enumerate(){ if i<13{ st.visits[i]=x.parse().unwrap_or(0); } } },
        "agg"=>{ if t.len()>=6 { st.aggn=t[1].parse().unwrap_or(0); st.act=t[2].parse().unwrap_or(0.0); st.cons=t[3].parse().unwrap_or(0.0); st.surp=t[4].parse().unwrap_or(0.0); st.top=t[5].parse().unwrap_or(0.0); } },
        "active"=>st.active=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
        "goal"=>{ if t.len()>=4 { if let (Ok(id),Ok(tg))=(t[1].parse(),t[3].parse()){ goals.push((id,t[2].to_string(),tg)); } } },
        _=>{}
      }
    }
    if !goals.is_empty(){ let a=st.active.min(goals.len()-1); st.goal_metric=goals[a].1.clone(); st.goal_target=goals[a].2; }
  }
  st
}
impl State{
  fn known(&self)->usize{ self.visits.iter().filter(|&&v|v>0).count() }
  fn coverage(&self)->f64{ self.known() as f64/13.0 }
  fn competence(&self)->f64{ if self.aggn>0 { let a=self.act/self.aggn as f64; let c=self.cons/self.aggn as f64; 0.7*a+0.3*c } else {0.0} }
  fn surprise(&self)->f64{ if self.aggn>0 { self.surp/self.aggn as f64 } else {1.0} }
  fn balance(&self)->f64{ if self.aggn>0 { let t=self.top/self.aggn as f64; (1.0-((t-0.22).max(0.0)/0.5)).clamp(0.0,1.0) } else {0.0} }
  fn progress(&self)->f64{ match self.goal_metric.as_str(){ "coverage"=>self.coverage(), "competence"=>self.competence(), "low_surprise"=>1.0-self.surprise(), "balance"=>self.balance(), _=>0.0 } }
}
fn reply_state(st:&State)->String{
  format!("Estoy tras {} experiencias (etapa de curriculo {}). Salas conocidas {}/13 ({:.0}%). Mi meta activa es «{}» target {:.2}, progreso {:.2}.\nLargo plazo: accion {:.2}, consecuencia {:.2}, sorpresa {:.2}, balance~{:.2}. Memoria: {} bytes.",
    st.runs, st.stage, st.known(), st.coverage()*100.0, st.goal_metric, st.goal_target, st.progress(),
    if st.aggn>0{st.act/st.aggn as f64}else{0.0}, if st.aggn>0{st.cons/st.aggn as f64}else{0.0}, st.surprise(), st.balance(), st.bytes)
}
fn spawn_agent(runs:&Path, agent:&Path, args:&[&str])->String{
  let mut cmd=Command::new(agent); cmd.args(args);
  if let Some(cd)=crate_dir(){ cmd.current_dir(cd); }
  match cmd.output(){
    Ok(o)=>{ let s=String::from_utf8_lossy(&o.stdout).to_string(); let mut keep=Vec::new();
      for l in s.lines(){ let t=l.trim_start(); if t.starts_with("run ")||t.starts_with("REVISE")||t.starts_with("CURRICULUM")||t.starts_with("ACTIVE GOAL")||t.starts_with("METRICS")||t.starts_with("LONGTERM")||t.starts_with("CONSOLIDATE")||t.starts_with("GOALS history"){ keep.push(t.to_string()); } }
      if keep.is_empty(){ format!("Ejecute al agente; salida inesperada. Memoria en {}.",runs.display()) } else { let n=keep.len(); let take=if n>7{&keep[n-7..]}else{&keep[..]}; take.join("\n") }
    }
    Err(e)=>format!("No pude ejecutar al agente ({}). Compilalo con: cargo build --release --bin camina_persistent_goals",e),
  }
}

fn jesc(s:&str)->String{ let mut o=String::new(); for c in s.chars(){ match c{ '"'=>o.push_str("\\\""),'\\'=>o.push_str("\\\\"),'\n'=>o.push_str("\\n"),'\r'=>o.push_str("\\r"),'\t'=>o.push_str("\\t"), c if (c as u32)<0x20 => o.push_str(&format!("\\u{:04x}",c as u32)), _=>o.push(c) } } o }
fn jget_response(s:&str)->Option<String>{
  let key="\"response\":\""; let i=s.find(key)?+key.len(); let chars:Vec<char>=s[i..].chars().collect(); let mut out=String::new(); let mut k=0;
  while k<chars.len(){ let c=chars[k]; if c=='"'{break;}
    if c=='\\'{ k+=1; if k>=chars.len(){break;} let e=chars[k]; match e{ 'n'=>out.push('\n'),'t'=>out.push('\t'),'r'=>out.push('\r'),'"'=>out.push('"'),'\\'=>out.push('\\'),'/'=>out.push('/'),'u'=>{ if k+4<chars.len(){ let hex:String=chars[k+1..k+5].iter().collect(); if let Ok(cp)=u32::from_str_radix(&hex,16){ if let Some(ch)=char::from_u32(cp){ out.push(ch); } } k+=4; } }, _=>out.push(e) } }
    else { out.push(c); } k+=1; }
  let t=out.trim().to_string(); if t.is_empty(){None}else{Some(t)}
}
fn llm_reply(st:&State, facts:&[String], turns:&[(String,String)], user:&str)->Option<String>{
  if std::env::var("NEXUS_NO_LLM").is_ok(){ return None; }
  let model=std::env::var("NEXUS_LLM_MODEL").unwrap_or_else(|_|"qwen2.5-coder:7b".into());
  let mut hist=String::new();
  for (r,t) in turns.iter().rev().take(6).rev(){ hist.push_str(&format!("{}: {}\n", if r=="user"{"usuario"}else{"camina"}, t)); }
  let rec=if facts.is_empty(){"ninguno".to_string()}else{facts.join("; ")};
  let prompt=format!("Eres Camina. NO eres un asistente ni un chatbot: eres un agente que vive en una casa virtual, aprende de su experiencia y persigue su propia meta de competencia, que tu mismo te pones y revisas. Nunca ofrezcas ayuda, nunca digas \"asistente\" ni \"chatbot\", y no termines con preguntas de servicio.\nVoz: primera persona, espanol, natural, calida, concreta, 2-3 frases.\nTUS DATOS REALES (no inventes otros): {} experiencias; conoces {}/13 salas; meta activa: {} (progreso {:.2} de {:.2}); accion {:.2}; consecuencia {:.2}; sorpresa {:.2}.\nRECUERDOS DEL USUARIO: {}.\nHISTORIAL RECIENTE:\n{}\nConversa usando esos datos y recuerdos; si no sabes algo, dilo; no hables de comandos ni de codigo.\nUsuario: {}\nCamina:",
    st.runs, st.known(), st.goal_metric, st.progress(), st.goal_target,
    if st.aggn>0{st.act/st.aggn as f64}else{0.0}, if st.aggn>0{st.cons/st.aggn as f64}else{0.0}, st.surprise(), rec, hist, user);
  let body=format!("{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false,\"options\":{{\"temperature\":0.6,\"num_predict\":160}}}}",jesc(&model),jesc(&prompt));
  let mut child=Command::new("curl").args(["-s","--max-time","90","-X","POST","http://localhost:11434/api/generate","-H","Content-Type: application/json","--data-binary","@-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
  { let mut si=child.stdin.take()?; si.write_all(body.as_bytes()).ok()?; }
  let out=child.wait_with_output().ok()?;
  if !out.status.success(){ return None; }
  jget_response(&String::from_utf8_lossy(&out.stdout))
}

fn main(){
  let runs=find_runs();
  let mem=runs.join("persistent_goals_memory.txt");
  let chat=runs.join("chat_memory.txt");
  let agent_exe=std::env::current_exe().ok().map(|e| e.with_file_name("camina_persistent_goals")).unwrap_or_else(|| PathBuf::from("camina_persistent_goals"));
  fs::create_dir_all(&runs).ok();
  let mut turns:Vec<(String,String)>=Vec::new();
  let mut facts:Vec<String>=Vec::new();
  if let Ok(s)=fs::read_to_string(&chat){ for line in s.lines(){ if let Some(r)=line.strip_prefix("turn user "){turns.push(("user".into(),r.to_string()));} else if let Some(r)=line.strip_prefix("turn bot "){turns.push(("bot".into(),r.replace("\\n","\n")));} else if let Some(f)=line.strip_prefix("fact "){facts.push(f.to_string());} } }
  let st=read_state(&mem);
  println!("=== chat con el agente (memoria persistente) ===");
  println!("Reanudo {} turnos previos y {} recuerdos. Estado: {} experiencias, meta «{}» ({:.2}/{:.2}).",turns.len(),facts.len(),st.runs,st.goal_metric,st.progress(),st.goal_target);
  println!("Escribe «ayuda» para ver lo que puedo hacer. Todo queda en memoria.\n");
  let stdin=io::stdin(); let mut out=io::stdout();
  let save=|turns:&Vec<(String,String)>,facts:&Vec<String>|{ let mut s=String::new(); for (r,t) in turns{ s.push_str(&format!("turn {} {}\n",r,t.replace('\n',"\\n"))); } for f in facts{ s.push_str(&format!("fact {}\n",f)); } let _=fs::write(&chat,s); };
  loop{
    print!("tu> "); out.flush().ok();
    let mut line=String::new(); if stdin.lock().read_line(&mut line).unwrap_or(0)==0{ break; }
    let msg=line.trim().to_string(); if msg.is_empty(){ continue; }
    let n=norm(&msg); let mut bot=String::new();
    if n.contains("salir")||n.contains("adios")||n=="exit"||n=="quit"{ bot.push_str("Hasta luego. Guardo todo en memoria para la proxima."); turns.push(("user".into(),msg.clone())); turns.push(("bot".into(),bot.clone())); save(&turns,&facts); println!("yo> {}\n",bot); break; }
    else if n.contains("ayuda")||n.contains("help"){ bot.push_str("Puedo: «estado», «meta», «corre» (avanzo 3 experiencias), «recuerda que ...», «olvida ...», «que recuerdas», «consolida», «reset», «salir»."); }
    else if n.starts_with("recuerda ")||n.starts_with("apunta ")||n.starts_with("memoriza ")||n.starts_with("guarda "){
      let fact=msg.splitn(2,' ').nth(1).unwrap_or("").trim().to_string(); if fact.is_empty(){ bot.push_str("Dime que quieres que recuerde: «recuerda que ...»."); } else { facts.push(fact.clone()); bot=format!("Anotado en mi memoria persistente: «{}». Lo recordare en futuras sesiones.",fact); }
    }
    else if n.starts_with("olvida "){ let q=norm(msg.splitn(2,' ').nth(1).unwrap_or("")); let before=facts.len(); facts.retain(|f| !norm(f).contains(&q)); bot=if facts.len()<before{format!("Hecho: olvide {} recuerdo(s) que coincidian.",before-facts.len())}else{"No encontre recuerdos que coincidan.".into()}; }
    else if n.contains("que recuerdas")||n.contains("memoria")||n.contains("que sabes de mi"){ if facts.is_empty(){ bot.push_str("Aun no me has pedido recordar nada. Prueba: «recuerda que ...»."); } else { bot.push_str(&format!("Recuerdos persistentes ({}):\n",facts.len())); for (i,f) in facts.iter().enumerate(){ bot.push_str(&format!("  {}. {}\n",i+1,f)); } bot.push_str(&format!("Turnos de conversacion guardados: {}.",turns.len()+1)); } }
    else if n.contains("consolida"){ bot.push_str("Consolidando memoria...\n"); bot.push_str(&spawn_agent(&runs,&agent_exe,&["consolidate"])); }
    else if n.contains("reset")||n.contains("reinicia"){ bot.push_str("Reiniciando memoria del agente...\n"); bot.push_str(&spawn_agent(&runs,&agent_exe,&["reset"])); }
    else if n.contains("corre")||n.contains("ejecuta")||n.contains("entrena")||n.contains("avanza")||n.contains("sigue"){ bot.push_str("Avanzando (3 experiencias nuevas)...\n"); bot.push_str(&spawn_agent(&runs,&agent_exe,&[])); }
    else if n=="estado"||n=="status"||n.contains("dame el estado")||n.contains("estado exacto"){ let s2=read_state(&mem); bot.push_str(&reply_state(&s2)); }
    else if n=="meta"||n=="objetivo"||n.contains("meta activa"){ let s2=read_state(&mem); bot=format!("Meta activa «{}» target {:.2}; progreso actual {:.2}. Las metas se auto-revisan desde mi propio estado y persisten en memoria.",s2.goal_metric,s2.goal_target,s2.progress()); }
    else { let s2=read_state(&mem); match llm_reply(&s2,&facts,&turns,&msg){ Some(r)=>bot.push_str(&r), None=>bot.push_str("Ahora no puedo generar lenguaje libre (Ollama no responde). Puedo: estado, meta, corre, recuerda ..., que recuerdas, consolida, salir.") } }
    turns.push(("user".into(),msg.clone())); turns.push(("bot".into(),bot.clone())); save(&turns,&facts);
    println!("yo> {}\n",bot);
  }
  save(&turns,&facts);
}
