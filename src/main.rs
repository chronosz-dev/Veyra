// Veyra by chronosz | SPDX-License-Identifier: MIT
#![cfg_attr(not(test),windows_subsystem="windows")]
mod engine;
mod language;
use language::Language;
use engine::*;
use eframe::egui::{self,Color32 as Color,RichText as Text};
use std::sync::{Arc,atomic::{AtomicBool,Ordering},mpsc::{self,Receiver}};
mod design;
use design::*;

#[derive(Default)]
struct App{
 lang:Language, save_error:bool,
 category:usize, query:String,
 selected:[bool;21], scan:usize, confirm:bool, report:bool,
 rx:Option<Receiver<(usize,String)>>,stop:Arc<AtomicBool>,
 done:usize,total:usize,log:String, elevated:bool,
}
impl App{
 fn plan(&self)->Vec<usize>{
  (1..=STEPS.len()).filter(|&i|self.selected[i-1]).collect()
 }
 fn start(&mut self,ctx:egui::Context){
  let plan=self.plan();
  self.total=plan.len();
  self.done=0;
  self.report=true;
  self.log.clear();
  self.stop=Arc::default();
  let stop=self.stop.clone();
  let scan=self.scan;
  let lang=self.lang;
  let(tx,rx)=mpsc::channel();
  self.rx=Some(rx);
  std::thread::spawn(move||{
   if let Err(e)=run(lang,plan,scan,stop,|n,s|{let _=tx.send((n,s));ctx.request_repaint()}){
    let _=tx.send((usize::MAX,format!("{}: {e}",lang.text("Günlük hatası","Log error"))));
   }
   drop(tx);
   ctx.request_repaint()
  });
 }
}
impl eframe::App for App{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  if let Some(rx)=&self.rx{
   loop{match rx.try_recv(){
    Ok((n,s))=>{if n!=usize::MAX{self.done=n}self.log.push_str(&s);self.log.push_str("\n\n")},
    Err(mpsc::TryRecvError::Disconnected)=>{self.rx=None;break},
    Err(_)=>break
   }}
  }
  let busy=self.rx.is_some();
  if busy && ctx.input(|i|i.viewport().close_requested()){
   ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
   self.stop.store(true,Ordering::Relaxed);
  }
  self.draw(ctx,busy);
 }
}
fn main()->eframe::Result{
 let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1140.,810.]).with_min_inner_size([880.,640.]),..Default::default()};
 eframe::run_native("Veyra",options,Box::new(|cc|{
  theme(&cc.egui_ctx);
  let mut app=App{lang:Language::load(),elevated:admin(),..Default::default()};
  for id in REPORTS{app.selected[id-1]=true}
  Ok(Box::new(app))
 }))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn ordered(){let a=App{selected:[true;21],..Default::default()};assert_eq!(a.plan(),(1..=21).collect::<Vec<_>>());assert_eq!(script(21,2),"Start-MpWDOScan");}
 #[test]fn isolated_cleanup(){
  let p=std::env::current_dir().unwrap().join(format!("target/test-{}",std::process::id()));
  std::fs::create_dir(&p).unwrap();
  std::fs::create_dir(p.join("empty")).unwrap();
  std::fs::write(p.join("keep"),"test").unwrap();
  assert_eq!(engine::clear(&p,true).unwrap(),1);
  assert!(p.join("keep").exists());
  assert_eq!(engine::clear(&p,false).unwrap(),1);
  std::fs::remove_dir(p).unwrap();
 }
}
