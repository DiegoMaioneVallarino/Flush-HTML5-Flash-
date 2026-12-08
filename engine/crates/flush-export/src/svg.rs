//! Static SVG subset writer. Invalid or unsupported objects abort the entire
//! export; only explicit, reported RGB quantization is permitted.
use flush_geometry::{WindingRule};
use flush_geometry::interchange::{VectorArtwork,InterchangeError,MAX_SVG_BYTES};
use flush_types::{Paint,LineCap,LineJoin};
use std::fmt::Write;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SvgLoss { pub item:usize,pub property:&'static str,pub reason:&'static str }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SvgExport {pub xml:String,pub losses:Vec<SvgLoss>}
fn paint(p:Paint,item:usize,property:&'static str,losses:&mut Vec<SvgLoss>)->(String,f64){
    match p{
        Paint::None=>("none".into(),1.),
        Paint::Solid(c)=>{let rgb=[c.r,c.g,c.b].map(|v|(v*255.).round() as u8);if [c.r,c.g,c.b]!=rgb.map(|v|v as f64/255.){losses.push(SvgLoss{item,property,reason:"RGB quantized to 8-bit sRGB"});}(format!("#{:02x}{:02x}{:02x}",rgb[0],rgb[1],rgb[2]),c.a)},
        Paint::Gradient(_)=>unreachable!("validated before writing"),
    }
}
/// Export only detached, validated static vector artwork. No document, effects,
/// text, animation or width profile baking. Caller decides whether losses are acceptable.
pub fn export_svg(art:&VectorArtwork)->Result<SvgExport,InterchangeError>{
    art.validate()?;let mut xml=String::new();let mut losses=Vec::new();
    writeln!(xml,"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">",art.width,art.height,art.width,art.height).unwrap();
    for (i,row) in art.items.iter().enumerate(){
        let d=row.path.svg_path().map_err(|_|InterchangeError::new(Some(i),"invalid path"))?;
        let (fill,fa)=paint(row.fill,i,"fill",&mut losses);let (stroke,sa)=paint(row.stroke.paint,i,"stroke",&mut losses);
        let cap=match row.stroke.cap{LineCap::Butt=>"butt",LineCap::Round=>"round",LineCap::Square=>"square"};let join=match row.stroke.join{LineJoin::Miter=>"miter",LineJoin::Round=>"round",LineJoin::Bevel=>"bevel"};let rule=match row.path.winding(){WindingRule::NonZero=>"nonzero",WindingRule::EvenOdd=>"evenodd"};let [a,b,c,d0,e,f]=row.matrix;
        writeln!(xml,"  <path d=\"{d}\" fill=\"{fill}\" fill-opacity=\"{fa}\" fill-rule=\"{rule}\" stroke=\"{stroke}\" stroke-opacity=\"{sa}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" opacity=\"{}\" transform=\"matrix({a} {b} {c} {d0} {e} {f})\"/>",row.stroke.width,row.opacity).unwrap();
        if xml.len()>MAX_SVG_BYTES-7{return Err(InterchangeError::new(Some(i),"output budget"));}
    }
    xml.push_str("</svg>\n");Ok(SvgExport{xml,losses})
}
