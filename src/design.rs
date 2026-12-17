use super::*;
use egui::{vec2, Align2, FontId, Frame, Rect, Sense, Stroke, Ui, Pos2, Painter};
const BG:Color=Color::from_rgb(16,15,25);
const TILE:Color=Color::from_rgb(29,28,43);
const DIM:Color=Color::from_rgb(170,168,195);
const WHITE:Color=Color::from_rgb(247,245,255);
const VIOLET:Color=Color::from_rgb(125,87,244);
const LILAC:Color=Color::from_rgb(183,153,255);
const AQUA:Color=Color::from_rgb(68,230,193);
const PINK:Color=Color::from_rgb(255,131,164);
const BLUE:Color=Color::from_rgb(111,165,255);
const GOLD:Color=Color::from_rgb(255,190,102);
const COLORS:[Color;5]=[LILAC,AQUA,BLUE,PINK,GOLD];
const EN_GROUPS:[&str;5]=["All tasks","Cleanup","Repair","Security","Network & system"];
const GROUPS:[&str;5]=["Tüm işlemler","Temizlik","Onarım","Güvenlik","Ağ ve sistem"];
fn group(n:usize)->usize{
 match n{2..=5|7|11|14..=17=>1,1|8|9|18|19=>2,20|21=>3,_=>4}
}
pub fn theme(ctx:&egui::Context){
 let mut v=egui::Visuals::dark();
 v.override_text_color=Some(WHITE);
 v.selection.bg_fill=VIOLET;
 v.extreme_bg_color=Color::from_rgb(12,11,20);
 v.widgets.inactive.bg_fill=TILE;
 v.widgets.hovered.bg_fill=Color::from_rgb(54,48,80);
 v.widgets.noninteractive.bg_stroke=Stroke::new(1.0f32,Color::from_rgb(49,46,68));
 ctx.set_visuals(v);
 ctx.style_mut(|s|s.spacing.item_spacing=vec2(10.,10.));
}
fn label(p:&Painter,at:Pos2,s:impl ToString,size:f32,c:Color){
 p.text(at,Align2::LEFT_CENTER,s,FontId::proportional(size),c);
}
fn glow(p:&Painter,c:Pos2,r:f32,color:Color){
 for i in (1..=16).rev(){
  p.circle_filled(c,r*i as f32/16.,color.gamma_multiply(0.022));
 }
}
fn mark(p:&Painter,c:Pos2,k:usize,color:Color){
 let line=Stroke::new(1.8f32,color);
 let path=|pts:&[(f32,f32)]|{p.add(egui::Shape::line(pts.iter().map(|&(x,y)|c+vec2(x,y)).collect(),line));};
 match k{
  0=>for x in [-5.,5.]{for y in [-5.,5.]{p.rect_filled(Rect::from_center_size(c+vec2(x,y),vec2(7.,7.)),2,color);}},
  1=>{path(&[(0.,-10.),(3.,-3.),(9.,0.),(3.,3.),(0.,10.),(-3.,3.),(-9.,0.),(-3.,-3.),(0.,-10.)]);p.circle_filled(c+vec2(8.,-7.),2.,color);},
  2=>path(&[(-10.,0.),(-5.,0.),(-2.,-7.),(2.,7.),(5.,0.),(10.,0.)]),
  3=>{path(&[(0.,-9.),(8.,-6.),(7.,3.),(4.,7.),(0.,10.),(-4.,7.),(-7.,3.),(-8.,-6.),(0.,-9.)]);path(&[(-3.,0.),(-1.,2.),(3.,-2.)])},
  4=>{p.circle_stroke(c,8.,line);path(&[(-8.,0.),(8.,0.)]);path(&[(0.,-8.),(-3.,0.),(0.,8.),(3.,0.),(0.,-8.)])},
  _=>{p.circle_stroke(c,8.,line);path(&[(0.,-5.),(0.,0.),(4.,2.)])}
 }
}
fn action(ui:&mut Ui,name:&str,w:f32,primary:bool)->bool{
 let b=egui::Button::new(Text::new(name).size(15.).strong().color(WHITE))
   .fill(if primary{VIOLET}else{TILE}).corner_radius(11).stroke(Stroke::NONE);
 ui.add_sized([w,40.],b).clicked()
}
fn nav(ui:&mut Ui,name:&str,k:usize,active:bool)->bool{
 let (r,res)=ui.allocate_exact_size(vec2(ui.available_width(),40.),Sense::click());
 let p=ui.painter();
 if active||res.hovered(){p.rect_filled(r,10,if active{Color::from_rgb(48,38,81)}else{TILE});}
 let c=if active{LILAC}else{DIM};
 mark(p,r.left_center()+vec2(21.,0.),k,c);
 label(p,r.left_center()+vec2(44.,0.),name,15.,if active{WHITE}else{DIM});
 res.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
fn preset(ui:&mut Ui,width:f32,i:usize,title:&str,sub:&str,active:bool)->bool{
 let (r,res)=ui.allocate_exact_size(vec2(width,104.),Sense::click());
 let p=ui.painter().with_clip_rect(r.shrink(1.).intersect(ui.clip_rect()));
 let c=[AQUA,LILAC,PINK][i];
 p.rect_filled(r,16,[Color::from_rgb(19,47,48),Color::from_rgb(44,34,76),Color::from_rgb(56,29,49)][i]);
 let center=r.right_center()+vec2(-36.,0.);
 glow(&p,center,52.,c);
 if active||res.hovered(){p.rect_stroke(r.shrink(1.),16,Stroke::new(1.5f32,c),egui::StrokeKind::Inside);}
 label(&p,r.min+vec2(16.,22.),format!("0{}   /   PLAN",i+1),11.,c);
 label(&p,r.min+vec2(16.,51.),title,18.,WHITE);
 label(&p,r.min+vec2(16.,78.),sub,13.,c);
 if width>235.{
  match i{
   0=>for (j,h) in [12.,27.,18.,39.,26.,14.].iter().enumerate(){
    p.rect_filled(Rect::from_center_size(center+vec2(j as f32*7.-18.,0.),vec2(4.,*h)),2,c);
   },
   1=>{for radius in [14.,22.]{p.circle_stroke(center,radius,Stroke::new(1.0f32,c.gamma_multiply(0.55)));}mark(&p,center,2,c)},
   _=>{for j in 0..12{let a=std::f32::consts::TAU*j as f32/12.;let d=vec2(a.cos(),a.sin());p.line_segment([center+d*13.,center+d*22.],Stroke::new(3.0f32,c));}mark(&p,center,1,c)}
  }
 }
 res.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
impl App{
 fn task(&mut self,ui:&mut Ui,n:usize,w:f32){
  let (name,desc)=self.lang.steps()[n-1];
  let c=COLORS[group(n)];
  let on=self.selected[n-1];
  let galley=ui.painter().layout(desc.into(),FontId::proportional(13.),DIM,w-72.);
  let (r,res)=ui.allocate_exact_size(vec2(w,54.+galley.size().y.max(34.)),if self.confirm{Sense::hover()}else{Sense::click()});
  let p=ui.painter();
  p.rect_filled(r,14,TILE);
  if on||res.hovered(){
   p.rect_filled(r,14,c.gamma_multiply(if on{0.085}else{0.035}));
   p.rect_stroke(r,14,Stroke::new(1.0f32,c.gamma_multiply(if on{0.72}else{0.3})),egui::StrokeKind::Inside);
  }
  let center=r.min+vec2(29.,28.);
  p.rect_filled(Rect::from_center_size(center,vec2(35.,35.)),11,c.gamma_multiply(0.12));
  mark(p,center,group(n),c);
  label(p,r.min+vec2(57.,25.),name,16.,WHITE);
  p.galley(r.min+vec2(57.,44.),galley,DIM);
  let t=r.right_top()+vec2(-32.,25.);
  p.rect_filled(Rect::from_center_size(t,vec2(34.,19.)),10,if on{c}else{Color::from_rgb(64,62,82)});
  p.circle_filled(t+vec2(if on{7.}else{-7.},0.),6.5,if on{BG}else{DIM});
  if !self.confirm && res.on_hover_cursor(egui::CursorIcon::PointingHand).clicked(){self.selected[n-1]=!on}
 }
 pub fn draw(&mut self,ctx:&egui::Context,busy:bool){
  let lang=self.lang;
  let groups=if lang==Language::English{EN_GROUPS}else{GROUPS};
  egui::SidePanel::left("nav").exact_width(206.).resizable(false).frame(Frame::new().fill(Color::from_rgb(10,9,17)).inner_margin(16)).show(ctx,|ui|{
   let (r,_)=ui.allocate_exact_size(vec2(165.,65.),Sense::hover());
   let p=ui.painter();
   let a=r.left_center()+vec2(23.,0.);
   glow(p,a,33.,VIOLET);
   p.rect_filled(Rect::from_center_size(a,vec2(37.,37.)),12,VIOLET);
   mark(p,a,1,WHITE);
   label(p,a+vec2(30.,0.),"Veyra",25.,WHITE);
   ui.add_space(12.);
   ui.add_enabled_ui(!busy,|ui|{
    if nav(ui,lang.text("Bakım planı","Maintenance plan"),0,!self.report){self.report=false;self.confirm=false;self.category=0;self.query.clear()}
    if nav(ui,lang.text("İşlem günlüğü","Activity log"),5,self.report){self.report=true;self.confirm=false}
    ui.add_space(16.);
    ui.label(Text::new(lang.text("   KATEGORİLER","   CATEGORIES")).size(11.).color(DIM));
    for (i,name) in groups.iter().enumerate().skip(1){
     if nav(ui,name,i,!self.report&&self.category==i){self.category=i;self.query.clear();self.report=false;self.confirm=false}
    }
   });
   ui.with_layout(egui::Layout::bottom_up(egui::Align::Min),|ui|{
    ui.label(Text::new(concat!("Veyra ", env!("CARGO_PKG_VERSION"), " by chronosz")).size(12.).color(DIM));
    ui.add_enabled_ui(!busy,|ui|{
     ui.horizontal(|ui|{
      ui.selectable_value(&mut self.lang,Language::Turkish,"Türkçe");
      ui.selectable_value(&mut self.lang,Language::English,"English");
     });
     if self.lang!=lang{
      self.query.clear();
      self.save_error=self.lang.save().is_err();
      ctx.request_repaint();
     }
     if self.save_error{ui.colored_label(GOLD,lang.text("Dil kaydedilemedi","Language not saved"));}
    });
    if action(ui,lang.text("Günlük klasörü","Open log folder"),166.,false){
     let _=std::fs::create_dir_all(logs()).and_then(|_|std::process::Command::new(system().with_file_name("explorer.exe")).arg(logs()).spawn());
    }
    ui.horizontal(|ui|{
     let (r,_)=ui.allocate_exact_size(vec2(16.,16.),Sense::hover());
     ui.painter().circle_filled(r.center(),4.,AQUA);
     ui.colored_label(AQUA,if self.elevated{lang.text("Yönetici modu","Administrator")}else{lang.text("Standart mod","Standard mode")});
    });
   });
  });
  let plan=self.plan();
  let allowed=self.elevated||plan.iter().all(|i|REPORTS.contains(i));
  if !self.report{
   egui::TopBottomPanel::bottom("selection").frame(Frame::new().fill(Color::from_rgb(22,20,35)).inner_margin(18)).show(ctx,|ui|{
    if self.selected[20]{
     ui.horizontal_wrapped(|ui|{
      ui.label("Defender");
      ui.add_enabled_ui(!self.confirm,|ui|{for (i,s) in [lang.text("Hızlı","Quick"),lang.text("Tam","Full"),lang.text("Çevrimdışı","Offline")].iter().enumerate(){ui.selectable_value(&mut self.scan,i,*s);}});
      if self.scan==2{ui.colored_label(PINK,lang.text("Bilgisayar yeniden başlayabilir!","Your PC may restart!"));}
     });
    }
    ui.horizontal(|ui|{
     ui.label(Text::new(format!("{} / 21   {}",plan.len(),lang.text("seçili","selected"))).color(LILAC).size(17.));
     if !allowed{ui.colored_label(GOLD,lang.text("Yönetici olarak açın","Run as administrator"));}
     ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
      ui.add_enabled_ui(allowed&&!plan.is_empty(),|ui|{
       if action(ui,if self.confirm{lang.text("Onayla ve başlat","Confirm and start")}else{lang.text("Planı incele","Review plan")},166.,true){
        if self.confirm{self.confirm=false;self.start(ctx.clone())}else{self.confirm=true}
       }
      });
      if action(ui,if self.confirm{lang.text("Geri dön","Back")}else{lang.text("Seçimi temizle","Clear selection")},135.,false){
       if self.confirm{self.confirm=false}else{self.selected.fill(false)}
      }
     });
    });
   });
  }
  egui::CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(26)).show(ctx,|ui|{
   glow(ui.painter(),ui.max_rect().right_top()-vec2(120.,0.),310.,Color::from_rgb(76,45,152));
   ui.label(Text::new(lang.text("VEYRA    /    SİSTEM BAKIM ASİSTANI","VEYRA    /    SYSTEM MAINTENANCE")).size(11.).color(LILAC));
   ui.horizontal(|ui|{
    ui.label(Text::new(if self.report{lang.text("İşlem günlüğü","Activity log")}else if self.confirm{lang.text("Planı onayla","Confirm plan")}else{lang.text("Bakım planı","Maintenance plan")}).size(29.).strong());
    if !self.report&&!self.confirm{
     ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
      ui.add(egui::TextEdit::singleline(&mut self.query).desired_width(185.).margin(vec2(14.,9.)).hint_text(lang.text("İşlem ara...","Search tasks...")));
     });
    }
   });
   ui.add_space(6.);
   if self.report{
    if self.total==0{
     ui.vertical_centered(|ui|{
      ui.add_space(90.);
      ui.label(Text::new(lang.text("Henüz işlem yok","No activity yet")).size(23.).color(LILAC));
      ui.colored_label(DIM,lang.text("Başlattığınız işlemlerin sonuçları burada görünecek.","Results will appear here when you run a plan."));
      if action(ui,lang.text("Plan oluştur","Create plan"),156.,true){self.report=false}
     });return
    }
    Frame::new().fill(TILE).corner_radius(16).inner_margin(18).show(ui,|ui|{
     ui.horizontal(|ui|{
      ui.colored_label(AQUA,format!("{} / {} {}",self.done,self.total,lang.text("işlem tamamlandı","tasks completed")));
      if busy{ui.spinner();if self.stop.load(Ordering::Relaxed){ui.label(lang.text("İşlem sonunda duracak","Stopping after this task"));}else if ui.button(lang.text("Kalanları iptal et","Cancel remaining")).clicked(){self.stop.store(true,Ordering::Relaxed)}}
     });
     ui.add(egui::ProgressBar::new(self.done as f32/self.total as f32).fill(VIOLET).desired_height(9.));
    });
    egui::ScrollArea::vertical().id_salt("log").stick_to_bottom(true).show(ui,|ui|{
     for line in self.log.split("\n\n").filter(|s|!s.is_empty()){
      let c=if line.starts_with("Tamamlandı")||line.starts_with("Completed"){AQUA}else if line.starts_with("Error")||line.starts_with("Log error")||line.contains("Hata")||line.contains("hatası"){PINK}else{DIM};
      if let Some((summary,detail))=line.split_once("\nTeknik ayrıntı: ").or_else(||line.split_once("\nTechnical detail: ")){
       ui.label(Text::new(summary).color(c).size(15.));
       ui.collapsing(lang.text("Teknik ayrıntılar","Technical details"),|ui|{ui.monospace(detail);});
      }else{ui.label(Text::new(line).color(c).size(15.));}
      ui.separator();
     }
    });return
   }
   if self.confirm{
    ui.colored_label(GOLD,lang.text("Seçilen işlemleri kontrol edin. Silinen dosyalar geri alınamaz.","Review the selected tasks. Deleted files cannot be recovered."));
   }else{
    let presets=[REPORTS.to_vec(),vec![1,8,9],(1..=21).collect()];
    ui.horizontal(|ui|{
     let w=(ui.available_width()-20.)/3.;
     for (i,(title,sub)) in [(lang.text("Sadece rapor","Reports only"),lang.text("2 işlem","2 tasks")),(lang.text("Onarım","Repair"),lang.text("3 işlem","3 tasks")),(lang.text("Tam bakım","Full maintenance"),lang.text("21 işlem","21 tasks"))].iter().enumerate(){
      if preset(ui,w,i,title,sub,plan==presets[i]){
       self.selected.fill(false);for n in &presets[i]{self.selected[*n-1]=true}
       self.category=0;self.query.clear()
      }
     }
    });
    ui.add_space(6.);
   }
   let q=self.query.trim().to_lowercase().replace("i\u{307}","i");
   let ids:Vec<_>=(1..=21).filter(|&n|if self.confirm{self.selected[n-1]}else{
    (self.category==0||group(n)==self.category)&&format!("{} {}",self.lang.steps()[n-1].0,self.lang.steps()[n-1].1).to_lowercase().replace("i\u{307}","i").contains(&q)
   }).collect();
   ui.horizontal(|ui|{
    ui.label(Text::new(if self.confirm{lang.text("Seçilen işlemler","Selected tasks")}else{groups[self.category]}).size(19.).strong());
    ui.colored_label(LILAC,ids.len().to_string());
    if self.category!=0&&!self.confirm&&ui.link(lang.text("Tümünü göster","Show all")).clicked(){self.category=0}
   });
   if ids.is_empty(){ui.colored_label(DIM,lang.text("Eşleşen işlem yok.","No matching tasks."));}
   egui::ScrollArea::vertical().id_salt((self.confirm,self.category,&q)).auto_shrink([false,false]).show(ui,|ui|{
    let cols=if ui.available_width()>710.{2}else{1};
    let w=(ui.available_width()-12.-(cols-1) as f32*10.)/cols as f32;
    for row in ids.chunks(cols){ui.horizontal_top(|ui|{for &n in row{self.task(ui,n,w)}});}
   });
  });
 }
}
