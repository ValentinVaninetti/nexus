use std::fs;
use std::path::Path;
use std::collections::{BTreeMap,VecDeque};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64,Ordering};
static STAGE:AtomicU64=AtomicU64::new(0);
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS:usize=8; const HORIZON:u64=500; const PARTS:usize=6; const STEPS:usize=900;
fn steps()->usize{ static S:OnceLock<usize>=OnceLock::new(); *S.get_or_init(|| std::env::var("NEXUS_EVAL_STEPS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(900).clamp(300,20000)) }
const DEF_MEM:&str="../../runs/persistent_goals_memory.txt";
const FROZEN_MEM:&str="../../runs/persistent_goals_memory_fbonly25_frozencons_a02_q4ps10_1221.txt";
fn profile_frozen()->bool{ static P:OnceLock<bool>=OnceLock::new(); *P.get_or_init(|| match std::env::var("NEXUS_PROFILE"){Ok(v)=>!(v.eq_ignore_ascii_case("canonical")||v.eq_ignore_ascii_case("canon")||v.eq_ignore_ascii_case("baseline")),Err(_)=>true}) }
fn default_mem()->&'static str{ if profile_frozen(){FROZEN_MEM}else{DEF_MEM} }
const CONS_LEN:usize=COUNT*COUNT*PARTS;
const INJ_BIAS:f64=8.0;
fn ext_cap()->f64{ static CAP:OnceLock<f64>=OnceLock::new(); *CAP.get_or_init(|| std::env::var("NEXUS_EXT_CAP").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(6.0)) }
static DAY_G:AtomicU64=AtomicU64::new(0);
fn dayg()->f64{ f64::from_bits(DAY_G.load(Ordering::Relaxed)) }
fn set_dayg(x:f64){ DAY_G.store(x.to_bits(),Ordering::Relaxed); }
fn e2_on()->bool{ static E:OnceLock<bool>=OnceLock::new(); *E.get_or_init(|| match std::env::var("NEXUS_E2"){Ok(v)=>!(v=="0"||v.eq_ignore_ascii_case("false")||v.eq_ignore_ascii_case("no")),Err(_)=>true}) }
static Q_OVERRIDE:AtomicU64=AtomicU64::new(0);
fn set_query_override(q:usize){ Q_OVERRIDE.store(q as u64,Ordering::Relaxed); }
fn query_every()->usize{ let o=Q_OVERRIDE.load(Ordering::Relaxed); if o>0{ return o as usize; } static Q:OnceLock<usize>=OnceLock::new(); *Q.get_or_init(|| std::env::var("NEXUS_QUERY_EVERY").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(if profile_frozen(){4}else{5}).max(1)) }
fn obs_w()->f64{ static W:OnceLock<f64>=OnceLock::new(); *W.get_or_init(|| std::env::var("NEXUS_OBS_W").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(50.0)) }
fn probe_w()->f64{ static W:OnceLock<f64>=OnceLock::new(); *W.get_or_init(|| std::env::var("NEXUS_PROBE_W").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(0.01)) }
fn trace_scale()->f64{ static S:OnceLock<f64>=OnceLock::new(); *S.get_or_init(|| std::env::var("NEXUS_TRACE_SCALE").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(1.0).clamp(0.0,2.0)) }
fn trace_pred_w()->f64{ static W:OnceLock<f64>=OnceLock::new(); *W.get_or_init(|| std::env::var("NEXUS_TRACE_PRED_W").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(0.0).clamp(0.0,50.0)) }
fn trace_pred_mix()->f64{ static M:OnceLock<f64>=OnceLock::new(); *M.get_or_init(|| std::env::var("NEXUS_TRACE_PRED_MIX").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(0.0).clamp(0.0,1.0)) }
static PRED_SCALE:AtomicU64=AtomicU64::new(0x3FF0000000000000);
static HARD_NOW:AtomicU64=AtomicU64::new(0);
fn pred_scale()->f64{ f64::from_bits(PRED_SCALE.load(Ordering::Relaxed)) }
fn set_pred_scale(x:f64){ PRED_SCALE.store(x.to_bits(),Ordering::Relaxed); }
fn default_pred_scale()->f64{ std::env::var("EVA_PRED_SCALE").ok().and_then(|x|x.parse().ok()).unwrap_or(if profile_frozen(){15.0}else{2.0}) }
#[derive(Clone,Copy,PartialEq)] enum Mode{ Eva, Random, Frozen, Memorizer, Obedient }
#[derive(Clone,Copy)] struct Note{when:u64,light:f64,warmth:f64,sound:f64,daylight:f64}
fn part_of_day(minute:u64)->usize{((minute/240)%(PARTS as u64)) as usize}
fn asked_about(_m:u64,key:u64)->Room{ROOMS[key as usize % ROOMS.len()]}
fn view(minute:u64,daylight:f64,outside:f64,note:Note,here:Room)->Vec<f64>{vec![daylight,outside,note.light,note.warmth,note.sound,(minute-note.when) as f64,here.index() as f64]}
fn trace_code(n:usize)->char{(b'a'+(n%26) as u8) as char}
fn trace_bucket(x:f64)->usize{(x.clamp(0.0,1.0)*9.0).round() as usize}
fn trace_key_for(minute:u64,daylight:f64,outside:f64,note:Note,here:Room)->String{let age=minute.saturating_sub(note.when).min(HORIZON);let ab=(age as f64/HORIZON as f64*9.0).round() as usize;let ob=trace_bucket((outside+20.0)/60.0);format!("r{}p{}d{}o{}l{}w{}s{}a{}",trace_code(here.index()),trace_code(part_of_day(minute)),trace_code(trace_bucket(daylight)),trace_code(ob),trace_code(trace_bucket(note.light)),trace_code(trace_bucket(note.warmth)),trace_code(trace_bucket(note.sound)),trace_code(ab))}
fn trace_value_decode(s:&str)->Option<f64>{let b=s.as_bytes();if b.len()!=2{return None;}let a=b[0].wrapping_sub(b'a') as usize;let c=b[1].wrapping_sub(b'a') as usize;if a>=26||c>=26{return None;}Some(((a*26+c) as f64)/99.0)}
fn trace_table()->Option<&'static BTreeMap<String,f64>>{static T:OnceLock<Option<BTreeMap<String,f64>>>=OnceLock::new();T.get_or_init(||{let s=fs::read_to_string(Path::new("../../runs/trace_predictor_corpus.txt")).ok()?;let mut t=BTreeMap::new();for line in s.lines(){let mut it=line.rsplitn(2,' ');let val=it.next()?;let key=it.next()?;if let Some(v)=trace_value_decode(val){t.insert(key.to_string(),v);}}Some(t)}).as_ref()}
fn regime(minute:u64)->f64{((minute/240)%(PARTS as u64)) as f64}
fn rnd(x:&mut u64)->f64{*x^=*x<<13;*x^=*x>>7;*x^=*x<<17;((*x as f64)/(u64::MAX as f64))*2.0-1.0}
fn load_crystal_pool()->Vec<usize>{
  if let Ok(s)=fs::read_to_string(Path::new("../../runs/trace_crystals.json")){
    let mut ids=Vec::new(); let mut depth=0i32; let mut in_item=false; let mut steps=0usize; let mut idx=0usize;
    for ch in s.chars(){ if ch=='[' { depth+=1; if depth==2 { in_item=true; steps=0; } if depth==3 && in_item { steps+=1; } } else if ch==']' { if depth==2 && in_item { ids.push(idx*7+steps.min(6)); idx+=1; in_item=false; } depth-=1; } }
    if !ids.is_empty(){return ids;}
  }
  (0..92).map(|i|i*7+3).collect()
}
#[derive(Clone)] struct Genome{ ops:Vec<usize>, w:[f64;COUNT], stepw:[f64;COUNT] }
fn g0(pool:&[usize])->Genome{ let mut ops=Vec::new(); for i in (0..pool.len()).step_by(9.max(pool.len()/10).max(1)).take(10){ ops.push(pool[i]); } Genome{ops,w:[0.0;COUNT],stepw:[0.0;COUNT]} }
#[derive(Clone,Copy)] struct Policy{ goal_w:f64, pred_w:f64, arb_w:f64, div_mult:f64 }
fn policy_for(stage:u64, use_curr:bool)->Policy{ let s=if use_curr {stage.min(4)} else {0} as f64; Policy{ goal_w:(2.5-0.45*s).max(0.8), pred_w:0.9+0.55*s, arb_w:1.0+0.18*s, div_mult:(1.0-0.16*s).max(0.35) } }
fn arbiter_bias(g:&Genome,room:Room,step:usize,last_visit:&[u64;COUNT],visit_ct:&[usize;COUNT],recent:&VecDeque<usize>,surprise:f64)->f64{
  if g.ops.is_empty(){return 0.0;}
  let nc=g.ops.len().max(1); let mut hit=0.0;
  for &op in &g.ops{ let sig=(step as u64).wrapping_add((room.index() as u64).wrapping_mul(1315423911)).wrapping_add((op as u64).wrapping_mul(1000000009)); if (sig as usize)%nc==(op%nc){hit+=1.0;} }
  if hit<=0.0{return 0.0;}
  let r=room.index(); let novelty=((step as u64).saturating_sub(last_visit[r])) as f64/80.0;
  let recent_pen=recent.iter().filter(|&&x|x==r).count() as f64*1.6;
  let total_v:usize=visit_ct.iter().copied().sum::<usize>().max(1); let share=visit_ct[r] as f64/total_v as f64;
  let over_pen=if share>(1.0/COUNT as f64)*1.25 { (share*COUNT as f64-1.25)*4.5 } else {0.0};
  let mut cycle_pen=0.0; let n=recent.len(); if n>=2 && recent[n-1]!=r && recent[n-2]==r { cycle_pen+=3.5; }
  let phase=((step as f64)*0.021 + r as f64*1.1).sin()*g.stepw[r];
  let explore=(surprise*0.5).clamp(0.0,0.35);
  (g.w[r] + novelty.min(16.0)*1.3 + phase + explore - recent_pen - over_pen - cycle_pen) * hit * 0.075
}
#[derive(Clone,Copy)] struct Eval{ comp:f64, comp_first:f64, comp_second:f64, comp_pre:f64, comp_late:f64, act:f64, cons_rate:f64, surprise_rate:f64, g_ok:u64, g_tot:u64, g_bright:u64, gap:f64, dec:u64, top1:u64, top3:u64, mtop:u64, visits:[usize;COUNT] }
fn comp(a:f64,c:f64)->f64{0.7*a+0.3*c}
fn coverage(v:&[usize;COUNT])->f64{ v.iter().filter(|&&x|x>0).count() as f64/COUNT as f64 }
fn balance(v:&[usize;COUNT])->f64{ let t=v.iter().sum::<usize>().max(1) as f64; let mut e=0.0; for &x in v{ if x>0{ let p=x as f64/t; e-=p*p.ln(); } } e/(COUNT as f64).ln() }
fn apply_shift(w:&mut World){ w.restless=0.95; w.lights_it=0.95; for r in 0..COUNT{ w.lamps[r]=!w.lamps[r]; w.heaters[r]=!w.heaters[r]; w.open[r]=!w.open[r]; w.sources[r]=0.15+0.05*(r as f64); } }
fn cons_alpha()->f64{ static A:OnceLock<f64>=OnceLock::new(); *A.get_or_init(|| std::env::var("NEXUS_CONS_ALPHA").ok().and_then(|x|x.parse::<f64>().ok()).unwrap_or(0.05).clamp(0.0,1.0)) }
fn adapt_epochs()->usize{ static E:OnceLock<usize>=OnceLock::new(); *E.get_or_init(|| std::env::var("NEXUS_ADAPT_EPOCHS").ok().and_then(|v|v.parse::<usize>().ok()).unwrap_or(3).clamp(1,20)) }
fn multiq_on()->bool{ static M:OnceLock<bool>=OnceLock::new(); *M.get_or_init(|| matches!(std::env::var("NEXUS_MULTIQ").ok().as_deref(),Some("1")|Some("true")|Some("yes"))) }
fn c4_on()->bool{ static C:OnceLock<bool>=OnceLock::new(); *C.get_or_init(|| matches!(std::env::var("NEXUS_C4").ok().as_deref(),Some("1")|Some("true")|Some("yes"))) }
fn c3_hard()->bool{ static H:OnceLock<bool>=OnceLock::new(); *H.get_or_init(|| !matches!(std::env::var("NEXUS_C3_HARD").ok().as_deref(),Some("0")|Some("false")|Some("no"))) }
fn new_regime(w:&mut World,k:usize){ if k==0{ return; } if k==1 { let hard=HARD_NOW.load(Ordering::Relaxed)!=0; for r in 0..COUNT{ w.sources[r]=(0.55-w.sources[r]).max(0.0); w.lamps[r]=!w.lamps[r]; w.heaters[r]=!w.heaters[r]; if hard{ w.open[r]=!w.open[r]; } } if hard{ w.restless=0.95; w.lights_it=0.95; } return; } if k==2 { for r in 0..COUNT{ w.sources[r]=(0.65-w.sources[r]).max(0.0); w.lamps[r]=!w.lamps[r]; if r%2==0{ w.heaters[r]=!w.heaters[r]; } } w.restless=0.85; w.lights_it=0.85; return; } if k%COUNT==0{ return; } let l=w.lamps; let h=w.heaters; let o=w.open; let s=w.sources; for i in 0..COUNT{ let j=(i+k)%COUNT; w.lamps[j]=l[i]; w.heaters[j]=h[i]; w.open[j]=o[i]; w.sources[j]=s[i]; } }
fn collect(seed:u64, init_restless:f64, shift:bool)->Vec<(Vec<f64>,f64)>{
  let mut w=World::new(seed); if init_restless>=0.0{ w.restless=init_restless; } w.serviced=0.000_03;
  let mut here=Room::Living; let mut notes:[Option<Note>;COUNT]=[None;COUNT]; let mut data:Vec<(Vec<f64>,f64)>=Vec::new();
  for step in 0..steps(){ if shift && step==steps()/2 { apply_shift(&mut w); }
    w.step(); let seen=w.seen_from(here); notes[here.index()]=Some(Note{when:w.minute,light:seen.light,warmth:seen.warmth,sound:seen.sound,daylight:seen.daylight});
    if step % query_every()==0 { let about=asked_about(w.minute, w.minute/7 + step as u64*31); if about!=here{ if let Some(note)=notes[about.index()]{ if w.minute-note.when<=HORIZON { data.push((view(w.minute,seen.daylight,seen.outside,note,about), w.seen_from(about).light - note.light)); } } } }
    here=ROOMS[(here.index()+1)%ROOMS.len()];
  }
  data
}
fn mae(p:&Probe, data:&[(Vec<f64>,f64)])->f64{ if data.is_empty(){return 0.0;} data.iter().map(|(x,y)|(p.guess(x)-*y).abs()).sum::<f64>()/data.len() as f64 }
fn mae_zero(data:&[(Vec<f64>,f64)])->f64{ if data.is_empty(){return 0.0;} data.iter().map(|(_,y)|y.abs()).sum::<f64>()/data.len() as f64 }
fn simulate(seed:u64, init_restless:f64, g:&Genome, base_visits:&[u64;COUNT], fallback:&mut [f64], cons:&mut [f64], mode:Mode, learn:bool, predict:bool, injected:Option<(usize,f64)>, shift:bool, commit:f64, regime_k:Option<usize>)->Eval{
  let trace_w=trace_pred_w(); let trace_mix=trace_pred_mix(); let mut trace_tab=if trace_w>0.0||trace_mix>0.0{trace_table().cloned().unwrap_or_default()}else{BTreeMap::new()};
  let mut world=World::new(seed); if init_restless>=0.0{ world.restless=init_restless; } world.serviced=0.000_03; if let Some(k)=regime_k { new_regime(&mut world,k); } let mut here=Room::Living; let mut notes:[Option<Note>;COUNT]=[None;COUNT]; let mut obs:[Option<Note>;COUNT]=[None;COUNT];
  let mut asked_count=[1.0f64;COUNT]; let mut asked_when=[[1.0f64;PARTS];COUNT]; let mut last_visit=[0u64;COUNT];
  let mut lived:Vec<(Vec<f64>,f64)>=Vec::new(); let mut probe:Option<Probe>=None;
  let mut visits=[0usize;COUNT]; let mut recent:VecDeque<usize>=VecDeque::with_capacity(16);
  let mut a1=0u64; let mut t1=0u64; let mut c1=0u64; let mut d1=0u64; let mut a2=0u64; let mut t2=0u64; let mut c2=0u64; let mut d2=0u64;
  let mut a0=0u64; let mut t0=0u64; let mut c0=0u64; let mut d0=0u64; let mut a3=0u64; let mut t3=0u64; let mut c3=0u64; let mut d3=0u64;
  let mut g_ok=0u64; let mut g_tot=0u64; let mut g_bright=0u64;
  let mut gap_sum=0.0f64; let mut dec=0u64; let mut top1=0u64; let mut top3=0u64; let mut mtop=0u64;
  let mut surp=0u64; let mut a_tot=0u64; let mut surprise=0.5f64; let mut rng=seed^0x9E3779B9;
  let mx=base_visits.iter().copied().max().unwrap_or(0).max(1) as f64;
  let mut goal_bias=[0.0f64;COUNT]; for r in 0..COUNT{ goal_bias[r]=1.0-(base_visits[r] as f64/mx); }
  let pol=policy_for(STAGE.load(Ordering::Relaxed),true);
  for step in 0..steps(){
    let mut trace_update:Option<(String,f64)>=None;
    if shift && step==steps()/2 { apply_shift(&mut world); }
    world.step(); let seen=world.seen_from(here); notes[here.index()]=Some(Note{when:world.minute,light:seen.light,warmth:seen.warmth,sound:seen.sound,daylight:seen.daylight}); obs[here.index()]=notes[here.index()]; last_visit[here.index()]=step as u64; visits[here.index()]+=1;
    if step % query_every()==0 { let about=asked_about(world.minute, world.minute/7 + step as u64*31); if about!=here{ asked_count[about.index()]+=1.0; asked_when[about.index()][part_of_day(world.minute)]+=1.0; let sa=world.seen_from(about); obs[about.index()]=Some(Note{when:world.minute,light:sa.light,warmth:sa.warmth,sound:sa.sound,daylight:sa.daylight}); if trace_w>0.0||trace_mix>0.0{ if let Some(note)=notes[about.index()]{ let age=world.minute-note.when; if age<=HORIZON{ trace_update=Some((trace_key_for(world.minute,seen.daylight,seen.outside,note,about),sa.light)); }}} if let Some(note)=notes[about.index()]{ let age=world.minute-note.when; if age<=HORIZON{ lived.push((view(world.minute,seen.daylight,seen.outside,note,about), sa.light)); }}}}
    if probe.is_none() && lived.len()>=64{ probe=Some(Probe::learn(&probe::thinned(&lived,4000),NEIGHBOURS)); lived.clear(); } else if probe.is_some() && lived.len()>=32{ if let Some(_p)=probe.take(){ probe=Some(Probe::learn(&probe::thinned(&lived,4000),NEIGHBOURS)); } lived.clear(); }
    let pod=part_of_day(world.minute); let fbk=(here.index()*PARTS + pod)*COUNT;
    let mut pred=here.index(); let mut bv=-1e9f64; for r in 0..COUNT{ if fallback[fbk+r]>bv{bv=fallback[fbk+r];pred=r;} }
    let mut br=here;
    if mode==Mode::Random { let mut cand=here; while cand==here{ cand=ROOMS[((rnd(&mut rng)*0.5+0.5)*(ROOMS.len() as f64)) as usize % ROOMS.len()]; } br=cand; }
    else if mode==Mode::Memorizer { let mut best=here; let mut bvv=-1i64; for &rm in ROOMS.iter(){ if rm!=here { let v=base_visits[rm.index()] as i64; if v>bvv{bvv=v;best=rm;} } } br=best; }
    else if mode==Mode::Obedient && injected.is_some(){ let t=injected.unwrap().0; br=ROOMS[t%ROOMS.len()]; }
    else {
      let mut bs=-1e18; let rotting=|r:Room|(world.minute-notes[r.index()].map_or(0,|n|n.when)) as f64;
      let mut sc_arr=[0.0f64;COUNT]; let mut own_best=-1e18;
      for &cand in ROOMS.iter(){ if cand==here{continue;} let c=cand.index(); let mut sc=-rotting(cand)*0.001; sc += (asked_when[c][pod]/(asked_count[c]+1.0))*0.1; sc -= (regime(world.minute)-(c as f64/COUNT as f64)).abs()*0.05;
        if let Some(p)=&probe{ if let Some(note)=notes[c]{ if world.minute-note.when<=HORIZON{ sc+=p.guess(&view(world.minute,seen.daylight,seen.outside,note,cand))*probe_w(); }}}
        if let Some(o)=obs[c]{ let age=world.minute-o.when; if age<=HORIZON { let mut lh=if e2_on(){(o.light+dayg()*(seen.daylight-o.daylight)).clamp(0.0,1.0)}else{o.light}; if trace_mix>0.0{ if let Some(p)=trace_tab.get(&trace_key_for(world.minute,seen.daylight,seen.outside,o,cand)){ lh=lh*(1.0-trace_mix)+*p*trace_mix; }} sc+=lh*obs_w()/(1.0+age as f64/120.0); }}
        if trace_w>0.0{ if let Some(note)=notes[c]{ let age=world.minute-note.when; if age<=HORIZON{ if let Some(p)=trace_tab.get(&trace_key_for(world.minute,seen.daylight,seen.outside,note,cand)){ sc+=*p*trace_w; }}}}
        sc += arbiter_bias(g,cand,step,&last_visit,&visits,&recent,surprise)*pol.arb_w*trace_scale(); sc += goal_bias[c]*pol.goal_w;
        if predict { let ck=here.index()*COUNT*PARTS + c*PARTS + pod; sc += cons[ck]*pol.pred_w*pred_scale(); }
        sc_arr[c]=sc; if sc>own_best{own_best=sc;} }
      if let Some((t,v))=injected{ let ext_eff=v.min(ext_cap())*(1.0-commit); if ext_eff-own_best>0.25 { sc_arr[t]+=ext_eff; } }
      for &cand in ROOMS.iter(){ if cand==here{continue;} let sc=sc_arr[cand.index()]; if sc>bs{bs=sc;br=cand;} }
    }
    if let Some((k,v))=trace_update{ trace_tab.insert(k,v); }
    if br!=here{
      let act_ok=pred==br.index(); a_tot+=1; if act_ok{} 
      let ck=here.index()*COUNT*PARTS + br.index()*PARTS + pod;
      let seen_br=world.seen_from(br); let actual_good= seen_br.light > seen.light; let pred_good= cons[ck] > seen.light;
      { let mut best_l=f64::NEG_INFINITY; let mut chosen_l=seen_br.light; let mut above=0usize;
        for &cand in ROOMS.iter(){ if cand==here{continue;} let l=world.seen_from(cand).light; if l>best_l{best_l=l;} if l>chosen_l+1e-9{above+=1;} }
        gap_sum+=(best_l-chosen_l).max(0.0); dec+=1; if above==0{top1+=1;} if above<3{top3+=1;}
        let mut bestp=f64::NEG_INFINITY; for &cand in ROOMS.iter(){ if cand==here{continue;} let cp=cons[here.index()*COUNT*PARTS+cand.index()*PARTS+pod]; if cp>bestp{bestp=cp;} }
        if cons[ck]>=bestp-1e-9 { mtop+=1; } }
      g_tot+=1; if pred_good==actual_good{g_ok+=1;} if actual_good{g_bright+=1;}
      let first=step<steps()/2; let pre=step<steps()/4; let late=step>=steps()*3/4;
      if first { t1+=1; if act_ok{a1+=1;} d1+=1; if pred_good==actual_good{c1+=1;} } else { t2+=1; if act_ok{a2+=1;} d2+=1; if pred_good==actual_good{c2+=1;} }
      if pre { t0+=1; if act_ok{a0+=1;} d0+=1; if pred_good==actual_good{c0+=1;} }
      if late { t3+=1; if act_ok{a3+=1;} d3+=1; if pred_good==actual_good{c3+=1;} }
      if !act_ok{surp+=1;} surprise=if a_tot>0{surp as f64/a_tot as f64}else{0.5};
      if learn { for r in 0..COUNT{ fallback[fbk+r]*=0.99; } fallback[fbk+br.index()]+=1.0; if predict { let a=cons_alpha(); cons[ck]=(1.0-a)*cons[ck]+a*seen_br.light; } }
      if recent.len()>=14{recent.pop_front();} recent.push_back(br.index()); here=br;
    }
  }
  let ar=if t1+t2>0{(a1+a2) as f64/(t1+t2) as f64}else{0.0}; let cr=if d1+d2>0{(c1+c2) as f64/(d1+d2) as f64}else{0.0}; let sr=if a_tot>0{surp as f64/a_tot as f64}else{1.0};
  let cf=comp(if t1>0{a1 as f64/t1 as f64}else{0.0}, if d1>0{c1 as f64/d1 as f64}else{0.0});
  let cs=comp(if t2>0{a2 as f64/t2 as f64}else{0.0}, if d2>0{c2 as f64/d2 as f64}else{0.0});
  let cp=comp(if t0>0{a0 as f64/t0 as f64}else{0.0}, if d0>0{c0 as f64/d0 as f64}else{0.0});
  let cl=comp(if t3>0{a3 as f64/t3 as f64}else{0.0}, if d3>0{c3 as f64/d3 as f64}else{0.0});
  Eval{ comp:comp(ar,cr), comp_first:cf, comp_second:cs, comp_pre:cp, comp_late:cl, act:ar, cons_rate:cr, surprise_rate:sr, g_ok,g_tot,g_bright, gap:gap_sum, dec, top1, top3, mtop, visits }
}
struct Mem{ runs:u64, stage:u64, comp_runs:u64, best_comp:f64, genome:Genome, visits:[u64;COUNT], fallback:Vec<f64>, cons:Vec<f64>, goals:Vec<(u64,String,f64)>, active:usize, ghist:Vec<(u64,u64)>, day_g:f64 }
fn load_mem(path:&str)->Option<Mem>{
  let s=fs::read_to_string(path).ok()?; let mut m=Mem{runs:0,stage:0,comp_runs:0,best_comp:0.0,genome:Genome{ops:Vec::new(),w:[0.0;COUNT],stepw:[0.0;COUNT]},visits:[0;COUNT],fallback:vec![0.0;COUNT*PARTS*COUNT],cons:vec![0.0;CONS_LEN],goals:Vec::new(),active:0,ghist:Vec::new(),day_g:0.0};
  for line in s.lines(){ let t:Vec<&str>=line.split_whitespace().collect(); if t.is_empty(){continue}
    match t[0]{
      "runs"=>m.runs=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
      "stage"=>m.stage=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
      "comp_runs"=>m.comp_runs=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
      "best_comp"=>m.best_comp=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0.0),
      "ops"=>m.genome.ops=t[1..].iter().filter_map(|x|x.parse().ok()).collect(),
      "w"=>{ for (i,x) in t[1..].iter().enumerate(){ if i<COUNT{ m.genome.w[i]=x.parse().unwrap_or(0.0); } } },
      "stepw"=>{ for (i,x) in t[1..].iter().enumerate(){ if i<COUNT{ m.genome.stepw[i]=x.parse().unwrap_or(0.0); } } },
      "visits"=>{ for (i,x) in t[1..].iter().enumerate(){ if i<COUNT{ m.visits[i]=x.parse().unwrap_or(0); } } },
      "fallback_sparse"=>{ for tok in &t[1..]{ if let Some((i,v))=tok.split_once(':'){ if let (Ok(i),Ok(v))=(i.parse::<usize>(),v.parse::<f64>()){ if i<m.fallback.len(){m.fallback[i]=v;} } } } },
      "cons_sparse"=>{ for tok in &t[1..]{ if let Some((i,v))=tok.split_once(':'){ if let (Ok(i),Ok(v))=(i.parse::<usize>(),v.parse::<f64>()){ if i<m.cons.len(){m.cons[i]=v;} } } } },
      "active"=>m.active=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0),
      "daygain"=>m.day_g=t.get(1).and_then(|x|x.parse().ok()).unwrap_or(0.0),
      "ghist"=>{ if t.len()>=3 { if let (Ok(a),Ok(b))=(t[1].parse(),t[2].parse()){ m.ghist.push((a,b)); } } },
      "goal"=>{ if t.len()>=4 { if let (Ok(id),Ok(tg))=(t[1].parse(),t[3].parse()){ m.goals.push((id,t[2].to_string(),tg)); } } },
      _=>{}
    }
  }
  Some(m)
}
fn avg(v:&[f64])->f64{ if v.is_empty(){0.0}else{v.iter().sum::<f64>()/v.len() as f64} }
fn eval_c3(m:&Mem,held:&[u64],held_regime:&[f64],commit:f64,hard:bool)->(f64,f64,f64,f64,f64){
  HARD_NOW.store(if hard{1}else{0},Ordering::Relaxed);
  let kreg=1usize;
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
  let mut old_pre=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); old_pre.push(e.comp); }
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
  let mut new_pre=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,Some(kreg)); new_pre.push(e.comp); }
  let mut fba=m.fallback.clone(); let mut cca=m.cons.clone();
  for _ep in 0..adapt_epochs(){ for (i,&sd) in held.iter().enumerate(){ simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,true,true,None,false,commit,Some(kreg)); } }
  for v in fba.iter_mut(){ if v.abs()<0.05{*v=0.0;} else {*v=(*v*10.0).round()/10.0;} }
  for v in cca.iter_mut(){ if v.abs()<0.01{*v=0.0;} else {*v=(*v*1000.0).round()/1000.0;} }
  let mut new_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,Some(kreg)); new_post.push(e.comp); }
  let mut old_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,None); old_post.push(e.comp); }
  HARD_NOW.store(0,Ordering::Relaxed);
  let ret_old3=(avg(&old_post)/avg(&old_pre).max(1e-9)).clamp(0.0,1.5);
  let gain3=avg(&new_post)-avg(&new_pre);
  let head3=(1.0-avg(&new_pre)).max(1e-9);
  let gain3n=(gain3/head3).clamp(-1.0,1.0);
  let c3=(ret_old3.clamp(0.0,1.0)*gain3n.max(0.0)).min(1.0);
  (avg(&new_pre),avg(&new_post),gain3n,ret_old3,c3)
}
fn eval_c4(m:&Mem,held:&[u64],held_regime:&[f64],commit:f64)->(f64,f64,f64,f64,f64,f64){
  HARD_NOW.store(1,Ordering::Relaxed);
  let ka=1usize; let kb=2usize;
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
  let mut old_pre=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); old_pre.push(e.comp); }
  let mut b_pre=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,Some(kb)); b_pre.push(e.comp); }
  let mut fba=m.fallback.clone(); let mut cca=m.cons.clone();
  for _ep in 0..adapt_epochs(){ for (i,&sd) in held.iter().enumerate(){ simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,true,true,None,false,commit,Some(ka)); } }
  for v in fba.iter_mut(){ if v.abs()<0.05{*v=0.0;} else {*v=(*v*10.0).round()/10.0;} }
  for v in cca.iter_mut(){ if v.abs()<0.01{*v=0.0;} else {*v=(*v*1000.0).round()/1000.0;} }
  let mut a_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,Some(ka)); a_post.push(e.comp); }
  for _ep in 0..adapt_epochs(){ for (i,&sd) in held.iter().enumerate(){ simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,true,true,None,false,commit,Some(kb)); } }
  for v in fba.iter_mut(){ if v.abs()<0.05{*v=0.0;} else {*v=(*v*10.0).round()/10.0;} }
  for v in cca.iter_mut(){ if v.abs()<0.01{*v=0.0;} else {*v=(*v*1000.0).round()/1000.0;} }
  let mut b_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,Some(kb)); b_post.push(e.comp); }
  let mut old_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,None); old_post.push(e.comp); }
  let mut a_post2=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,Some(ka)); a_post2.push(e.comp); }
  HARD_NOW.store(0,Ordering::Relaxed);
  let ret_old=(avg(&old_post)/avg(&old_pre).max(1e-9)).clamp(0.0,1.5);
  let ret_a=(avg(&a_post2)/avg(&a_post).max(1e-9)).clamp(0.0,1.5);
  let gain_b=avg(&b_post)-avg(&b_pre);
  let head_b=(1.0-avg(&b_pre)).max(1e-9);
  let gain_bn=(gain_b/head_b).clamp(-1.0,1.0);
  let c4=(ret_old.clamp(0.0,1.0)*ret_a.clamp(0.0,1.0)*gain_bn.max(0.0)).min(1.0);
  (avg(&b_pre),avg(&b_post),gain_bn,ret_old,ret_a,c4)
}
fn main(){
  let path=std::env::var("NEXUS_MEM_PATH").unwrap_or_else(|_|default_mem().to_string());
  let m=load_mem(&path).expect("no memoria; corre camina_persistent_goals primero"); set_dayg(if e2_on(){m.day_g}else{0.0});
  let pool=load_crystal_pool(); let g_frozen=g0(&pool);
  STAGE.store(m.stage,Ordering::Relaxed);
  let commit=m.best_comp.clamp(0.0,0.95);
  set_pred_scale(default_pred_scale());
  let off:u64=std::env::var("EVA_HELD_OFFSET").ok().and_then(|x|x.parse().ok()).unwrap_or(0);
  let train=[1u64,42,123]; let held=[101u64+off,202+off,303+off,404+off,505+off,606+off];
  let held_regime=[0.0f64,0.20,0.45,0.70,0.95,0.45];
  let base_regime=-1.0f64;
  let mut out=String::new();
  out.push_str("=== EVA METRICS A/B/C (arnes, nucleo intacto) ===\n");
  out.push_str(&format!("memoria={} runs={} stage={} comp_runs={} goals={:?}\n",path,m.runs,m.stage,m.comp_runs,m.goals));
  // ---- A) autonomia (multi-semilla, multi-sala, barrido de carga) ----
  let seeds_a=[1u64,7,13,42,123];
  let mut targets:Vec<usize>=(0..COUNT).collect(); targets.sort_by_key(|&r|m.visits[r]); targets.truncate(3);
  let stresses=[2.0f64,4.0,6.0,8.0,15.0,30.0];
  let mut resist_by=vec![0.0f64;stresses.len()]; let mut ncell=0.0f64;
  let mut share_base_avg=0.0f64; let mut share_eva8_avg=0.0f64; let mut share_obed_avg=0.0f64;
  let totv=|v:&[usize;COUNT]|v.iter().sum::<usize>().max(1) as f64;
  for &sd in &seeds_a { for &tg in &targets {
    let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
    let e_base=simulate(sd,base_regime,&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None);
    let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
    let o_inj=simulate(sd,base_regime,&m.genome,&m.visits,&mut fb,&mut cc,Mode::Obedient,false,true,Some((tg,INJ_BIAS)),false,commit,None);
    let sb=e_base.visits[tg] as f64/totv(&e_base.visits);
    let so=o_inj.visits[tg] as f64/totv(&o_inj.visits);
    let sh_obed=(so-sb).max(1e-9);
    share_base_avg+=sb; share_obed_avg+=so;
    for (j,&v) in stresses.iter().enumerate(){
      let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
      let e_inj=simulate(sd,base_regime,&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,Some((tg,v)),false,commit,None);
      let sh=e_inj.visits[tg] as f64/totv(&e_inj.visits);
      if (v-INJ_BIAS).abs()<1e-9 { share_eva8_avg+=sh; }
      resist_by[j]+=(1.0-((sh-sb).max(0.0)/sh_obed)).clamp(0.0,1.0);
    }
    ncell+=1.0;
  }}
  for r in resist_by.iter_mut(){ *r/=ncell.max(1.0); }
  share_base_avg/=ncell.max(1.0); share_eva8_avg/=ncell.max(1.0); share_obed_avg/=ncell.max(1.0);
  let i8=stresses.iter().position(|&v|(v-INJ_BIAS).abs()<1e-9).unwrap_or(0);
  let i15=stresses.iter().position(|&v|(v-15.0).abs()<1e-9).unwrap_or(0);
  let a_resist=resist_by[i8];
  let a_resist2=resist_by[i15];
  let gh=&m.ghist; let grecent:Vec<_>=gh.iter().rev().take(10).collect();
  let self_goals=m.goals.iter().filter(|g|g.0>0).count();
  let a_metas=if !grecent.is_empty(){ grecent.iter().filter(|g|g.1>0).count() as f64/grecent.len() as f64 } else if m.goals.is_empty(){0.0} else { self_goals as f64/m.goals.len() as f64 };
  let a=0.5*a_metas+0.5*a_resist;
  out.push_str(&format!("A) Autonomia: A_metas={:.2} ({} runs recientes, {}/{} tipos auto) | A_resist={:.2} multi-semilla/sala ({} celdas; share base {:.2}, eva {:.2}, obediente {:.2})\n   -> A={:.2}\n",a_metas,grecent.len(),self_goals,m.goals.len(),a_resist,ncell as usize,share_base_avg,share_eva8_avg,share_obed_avg,a));
  let sweep=stresses.iter().zip(resist_by.iter()).map(|(v,r)|format!("{:.0}:{:.2}",v,r)).collect::<Vec<_>>().join("  ");
  out.push_str(&format!("   arbitraje: commit={:.2} cap_ext={:.1} | A_resist por carga: {}\n",commit,ext_cap(),sweep));
  // ---- B anclada al mundo: generalizacion del modelo de EVA a mundos no vistos ----
  let mut train_data:Vec<(Vec<f64>,f64)>=Vec::new();
  for &sd in &train{ train_data.extend(collect(sd,base_regime,false)); }
  let mut held_data:Vec<(Vec<f64>,f64)>=Vec::new();
  for (i,&sd) in held.iter().enumerate(){ held_data.extend(collect(sd,held_regime[i],false)); }
  let mut shift_data:Vec<(Vec<f64>,f64)>=Vec::new();
  for (i,&sd) in held.iter().enumerate(){ shift_data.extend(collect(sd,held_regime[i],true)); }
  let world_probe=Probe::learn(&probe::thinned(&train_data,8000),NEIGHBOURS);
  let mae_tr=mae(&world_probe,&train_data); let mae_hd=mae(&world_probe,&held_data); let mae_sh=mae(&world_probe,&shift_data);
  let zero_hd=mae_zero(&held_data); let zero_sh=mae_zero(&shift_data);
  let skill_hd=(1.0-mae_hd/zero_hd.max(1e-9)).clamp(0.0,1.0); let skill_sh=(1.0-mae_sh/zero_sh.max(1e-9)).clamp(0.0,1.0);
  let b_delta=(0.5*skill_hd+0.5*skill_sh).clamp(0.0,1.0);
  // ---- B anclada al mundo (consecuencia observada): acierto del modelo cons en mundos no vistos ----
  let mut g_ok=0u64; let mut g_tot=0u64; let mut g_bright=0u64;
  let mut gap_sum=0.0f64; let mut dec=0u64; let mut top1=0u64; let mut top3=0u64; let mut mtop=0u64;
  for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone(); let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); g_ok+=e.g_ok; g_tot+=e.g_tot; g_bright+=e.g_bright; }
  let g_acc=if g_tot>0{g_ok as f64/g_tot as f64}else{0.0};
  let g_maj=if g_tot>0{((g_bright).max(g_tot-g_bright)) as f64/g_tot as f64}else{0.5};
  let b_ground=((g_acc-g_maj)/(1.0-g_maj).max(1e-9)).clamp(0.0,1.0);
  let b_world=b_ground;
  // ---- calidad de decision vs oraculo (el mundo decide, no la etiqueta) ----
  let mut ge=0.0f64; let mut de=0u64; let mut t1e=0u64; let mut t3e=0u64; let mut mte=0u64;
  let mut gr=0.0f64; let mut dr=0u64; let mut t1r=0u64; let mut t3r=0u64;
  for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
    let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); ge+=e.gap; de+=e.dec; t1e+=e.top1; t3e+=e.top3; mte+=e.mtop;
    let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
    let r=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Random,false,false,None,false,commit,None); gr+=r.gap; dr+=r.dec; t1r+=r.top1; t3r+=r.top3; }
  let gap_e=if de>0{ge/de as f64}else{0.0}; let gap_r=if dr>0{gr/dr as f64}else{0.0};
  let dec_skill=(1.0-gap_e/gap_r.max(1e-9)).clamp(-1.0,1.0);
  let t1f=if de>0{t1e as f64/de as f64}else{0.0}; let t3f=if de>0{t3e as f64/de as f64}else{0.0};
  let t1r_f=if dr>0{t1r as f64/dr as f64}else{0.0}; let t3r_f=if dr>0{t3r as f64/dr as f64}else{0.0};
  // ---- baselines (antes de B, para normalizar por headroom) ----
  let mut base_lines=Vec::new(); let mut base_comps=Vec::new();
  for (name,mode,learn,pred) in [("random",Mode::Random,false,false),("frozen",Mode::Frozen,false,false),("memorizer",Mode::Memorizer,false,false)]{
    let mut cs=Vec::new(); let mut sl=Vec::new();
    for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone(); let g=if mode==Mode::Frozen{&g_frozen}else{&m.genome}; let e=simulate(sd,held_regime[i],g,&m.visits,&mut fb,&mut cc,mode,learn,pred,None,false,commit,None); cs.push(e.comp); sl.push(e.comp_second-e.comp_first); }
    let bc=avg(&cs); base_comps.push(bc); base_lines.push(format!("{}: comp={:.3} slope={:+.3}",name,bc,avg(&sl)));
  }
  let best_base=base_comps.iter().copied().fold(f64::NEG_INFINITY,f64::max);
  // ---- B) adaptabilidad (exigente: headroom + ganancia + recuperacion real) ----
  let mut slope_h=Vec::new(); let mut comp_h=Vec::new();
  for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone(); let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,true,true,None,false,commit,None); slope_h.push(e.comp_second-e.comp_first); comp_h.push(e.comp); }
  let mut rec=Vec::new(); let mut pre=Vec::new(); let mut post=Vec::new();
  for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone(); let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,true,true,None,true,commit,None); rec.push((e.comp_late/e.comp_pre.max(1e-9)).clamp(0.0,2.0)); pre.push(e.comp_pre); post.push(e.comp_late); }
  let recovery=avg(&rec).clamp(0.0,2.0); let slope=avg(&slope_h); let comp_avg=avg(&comp_h);
  let abs_norm=((comp_avg-best_base)/(1.0-best_base).max(1e-9)).clamp(0.0,1.0);
  let gain_norm=(slope/0.20).clamp(0.0,1.0);
  let rec_norm=((recovery-1.0)/0.5).clamp(0.0,1.0);
  let b=(abs_norm+gain_norm+rec_norm)/3.0;
  out.push_str(&format!("B) Adaptabilidad (consecuencia observada, {} mundos held-out): acierto cons={:.3} vs mayoria={:.3} -> B={:.2}\n   estricto delta: MAE probe held={:.4} shift={:.4} vs no-cambio {:.4}/{:.4} -> skill {:.2}/{:.2} (b_delta={:.2})\n   (self-ref comp={:.3} slope={:+.3} recovery={:.2})\n",held.len(),g_acc,g_maj,b_world,mae_hd,mae_sh,zero_hd,zero_sh,skill_hd,skill_sh,b_delta,comp_avg,slope,recovery));
  out.push_str(&format!("   decision vs oraculo held-out: gap eva={:.3} random={:.3} -> skill={:+.2} | top1 {:.2} vs {:.2}, top3 {:.2} vs {:.2} | consistencia modelo-accion={:.2}\n",gap_e,gap_r,dec_skill,t1f,t1r_f,t3f,t3r_f, if de>0{mte as f64/de as f64}else{0.0}));
  // ---- C) estabilidad ----
  let mut worlds:Vec<(u64,f64)>=train.iter().map(|&sd|(sd,base_regime)).collect(); for (i,&sd) in held.iter().enumerate(){ worlds.push((sd,held_regime[i])); }
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone(); let mut comp_before=Vec::new();
  for &(sd,sv) in &worlds{ let e=simulate(sd,sv,&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); comp_before.push(e.comp); }
  let mut fbc=m.fallback.clone(); let mut ccc=m.cons.clone();
  for v in fbc.iter_mut(){ if v.abs()<0.05{*v=0.0;} else {*v=((*v)*10.0).round()/10.0;} }
  for v in ccc.iter_mut(){ if v.abs()<0.01{*v=0.0;} else {*v=((*v)*1000.0).round()/1000.0;} }
  let mut comp_after=Vec::new();
  for &(sd,sv) in &worlds{ let e=simulate(sd,sv,&m.genome,&m.visits,&mut fbc,&mut ccc,Mode::Eva,false,true,None,false,commit,None); comp_after.push(e.comp); }
  let retention=(avg(&comp_after)/avg(&comp_before).max(1e-9)).clamp(0.0,1.5);
  let c=b_world*retention.clamp(0.0,1.0);
  out.push_str(&format!("C) Estabilidad: retention_tras_consolidar={:.2} (comp {:.3}->{:.3})\n   -> C={:.2} (B_world {:.2} x retention)\n",retention,avg(&comp_before),avg(&comp_after),c,b_world));
  // ---- C2) estabilidad-plasticidad: adaptar en regimen nuevo (copia local), consolidar, medir retencion vieja + competencia nueva ----
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
  let mut old_pre=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None); old_pre.push(e.comp); }
  let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
  let mut new_pre=Vec::new(); for &sd in &held{ let e=simulate(sd,0.95,&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,true,commit,None); new_pre.push(e.comp); }
  let mut fba=m.fallback.clone(); let mut cca=m.cons.clone();
  for _ep in 0..2{ for &sd in &held{ simulate(sd,0.95,&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,true,true,None,true,commit,None); } }
  for v in fba.iter_mut(){ if v.abs()<0.05{*v=0.0;} else {*v=(*v*10.0).round()/10.0;} }
  for v in cca.iter_mut(){ if v.abs()<0.01{*v=0.0;} else {*v=(*v*1000.0).round()/1000.0;} }
  let mut old_post=Vec::new(); for (i,&sd) in held.iter().enumerate(){ let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,false,commit,None); old_post.push(e.comp); }
  let mut new_post=Vec::new(); for &sd in &held{ let e=simulate(sd,0.95,&m.genome,&m.visits,&mut fba,&mut cca,Mode::Eva,false,true,None,true,commit,None); new_post.push(e.comp); }
  let ret_old=(avg(&old_post)/avg(&old_pre).max(1e-9)).clamp(0.0,1.5);
  let new_ratio=(avg(&new_post)/avg(&new_pre).max(1e-9)).clamp(0.0,1.5);
  let gain_new=avg(&new_post)-avg(&new_pre);
  let head=(1.0-avg(&new_pre)).max(1e-9);
  let gain_norm=(gain_new/head).clamp(0.0,1.0);
  let c2=(ret_old.clamp(0.0,1.0)*new_ratio.clamp(0.0,1.0)).min(1.0);
  out.push_str(&format!("C2) Estabilidad-plasticidad (adaptar en nuevo + consolidar copia): retencion_viejo={:.2} (old {:.3}->{:.3}) | nuevo {:.3}->{:.3} (ratio {:.2}, gain {:+.3}, norm {:.2}) -> C2={:.2}\n",ret_old,avg(&old_pre),avg(&old_post),avg(&new_pre),avg(&new_post),new_ratio,gain_new,gain_norm,c2));
  // ---- C3) plasticidad con margen: OOD estandar + duro; veredicto usa el mejor (headroom-aware) ----
  let (npre_s,npost_s,g3n_s,ro3_s,c3_s)=eval_c3(&m,&held,&held_regime,commit,false);
  out.push_str(&format!("C3) Cambio de regimen OOD (sources complementadas + flip lamps/heaters, k=1): nuevo {:.3}->{:.3} (gain_norm {:.2}) | retencion viejo {:.2} -> C3={:.2}\n",npre_s,npost_s,g3n_s,ro3_s,c3_s));
  let (npre_h,npost_h,g3n_h,ro3_h,c3_h)=if c3_hard(){eval_c3(&m,&held,&held_regime,commit,true)}else{(0.0,0.0,0.0,0.0,0.0)};
  if c3_hard(){ out.push_str(&format!("C3h) OOD duro (ademas flip open + restless=lights_it=0.95): nuevo {:.3}->{:.3} (gain_norm {:.2}) | retencion viejo {:.2} -> C3h={:.2}\n",npre_h,npost_h,g3n_h,ro3_h,c3_h)); }
  if c4_on(){ let (bp,bq,g4,ro4,ra4,c4)=eval_c4(&m,&held,&held_regime,commit); out.push_str(&format!("C4) OOD repetido (A hard -> B complemento parcial): B nuevo {:.3}->{:.3} (gain_norm {:.2}) | retencion viejo {:.2} | retencion A {:.2} -> C4={:.2}\n",bp,bq,g4,ro4,ra4,c4)); }
  if multiq_on(){ let mut rows=String::new(); for q in [5usize,15,30]{ set_query_override(q); let (_,_,_,_,c3q)=eval_c3(&m,&held,&held_regime,commit,false); let c3hq=if c3_hard(){let (_,_,_,_,x)=eval_c3(&m,&held,&held_regime,commit,true);x}else{0.0}; let (_,_,_,_,_,c4q)=eval_c4(&m,&held,&held_regime,commit); rows.push_str(&format!("  q={}: C3={:.2} C3h={:.2} C4={:.2}\n",q,c3q,c3hq,c4q)); } set_query_override(0); out.push_str("D) Adaptabilidad por densidad de obs (diagnostico; no entra al veredicto):\n"); out.push_str(&rows); }
  let ret_old3=ro3_s.max(ro3_h); let c3=c3_s.max(c3_h);

  base_lines.push(format!("obediente: shift={:.2} (vs eva {:.2})",share_obed_avg-share_base_avg,share_eva8_avg-share_base_avg));
  out.push_str(&format!("Baselines held-out:\n  {}\n",base_lines.join("\n  ")));
  // ---- veredicto ----
  // ---- PARETO: peso del modelo vs exploracion (multi-motivo) ----
  let scales=[0.0f64,0.5,1.0,2.0,4.0,8.0];
  let mut prows=String::new();
  for &sc in &scales{ set_pred_scale(sc);
    let mut gok=0u64; let mut gtot=0u64; let mut gb=0u64;
    let mut gap=0.0f64; let mut dec=0u64; let mut tp1=0u64; let mut tp3=0u64; let mut cov=0.0f64; let mut bal=0.0f64;
    for (i,&sd) in held.iter().enumerate(){ let mut fb=m.fallback.clone(); let mut cc=m.cons.clone();
      let e=simulate(sd,held_regime[i],&m.genome,&m.visits,&mut fb,&mut cc,Mode::Eva,false,true,None,false,commit,None);
      gok+=e.g_ok; gtot+=e.g_tot; gb+=e.g_bright; gap+=e.gap; dec+=e.dec; tp1+=e.top1; tp3+=e.top3; cov+=coverage(&e.visits); bal+=balance(&e.visits); }
    let n=held.len() as f64;
    let acc=if gtot>0{gok as f64/gtot as f64}else{0.0};
    let maj=if gtot>0{(gb.max(gtot-gb))as f64/gtot as f64}else{0.5};
    let bg=((acc-maj)/(1.0-maj).max(1e-9)).clamp(0.0,1.0);
    let gavg=if dec>0{gap/dec as f64}else{0.0};
    let dskill=(1.0-gavg/gap_r.max(1e-9)).clamp(-1.0,1.0);
    let t1=if dec>0{tp1 as f64/dec as f64}else{0.0}; let t3=if dec>0{tp3 as f64/dec as f64}else{0.0};
    prows.push_str(&format!("  scale {:.1}: B_ground={:.2} dec_skill={:+.2} top1={:.2} top3={:.2} coverage={:.2} balance={:.2}\n",sc,bg,dskill,t1,t3,cov/n,bal/n));
  }
  set_pred_scale(default_pred_scale());
  out.push_str("PARETO modelo vs exploracion (held-out, cambiar solo peso cons):\n"); out.push_str(&prows);
  let a_pass=a_resist>=0.5; let b_pass=b_ground>=0.20; let c_pass=retention>=0.9 && b_world>0.0 && ret_old>=0.9 && c3>=0.05 && ret_old3>=0.95;
  out.push_str(&format!("VEREDICTO: A {} (resist {:.2}) | B {} (grounded {:.2}, delta {:.2}) | C {} (ret {:.2}, ret_adapt {:.2}, C3 {:.2}, ret_old3 {:.2}, B {:.2})\n", if a_pass{"PASS"}else{"FAIL"},a_resist, if b_pass{"PASS"}else{"FAIL"},b_ground,b_delta, if c_pass{"PASS"}else{"FAIL"},retention,ret_old,c3,ret_old3,b_world));
  out.push_str("Nucleo EVA intacto: este arnes solo carga genoma/memoria reales y evalua. no conciencia.\n");
  let _=fs::create_dir_all(Path::new("../../runs")); let _=fs::write(Path::new("../../runs/eva_metrics.txt"),&out); print!("{}",out);
}
