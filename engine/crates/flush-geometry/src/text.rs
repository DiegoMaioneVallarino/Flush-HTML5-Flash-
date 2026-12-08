//! Experimental outline composition for a single, already shaped horizontal run.
//! A font adapter must supply cubic contours in y-down font units, advances and
//! offsets. No font loading, shaping, fallback, document mutation or ID allocation.
use crate::{Contour,CubicSegment,PathError,VectorPath,Vertex,WindingRule,MAX_CONTOURS,MAX_SEGMENTS,MAX_COORDINATE};
use flush_types::{GeometryId,SegmentId,Vec2,VertexId};

pub const MAX_GLYPHS:usize=1024;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct GlyphAnchor {pub position:Vec2,pub incoming:Vec2,pub outgoing:Vec2}
#[derive(Debug,Clone,PartialEq)]
pub struct PositionedGlyph {pub advance:f64,pub offset:Vec2,pub contours:Vec<Vec<GlyphAnchor>>}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TextAlign {Left,Center,Right}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct TextLayout {pub origin:Vec2,pub size:f64,pub units_per_em:f64,pub align:TextAlign}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TextError {InvalidLayout,InvalidGlyph,Budget,EmptyOutline,IdCount,Path(PathError)}
#[derive(Debug,Clone,PartialEq)]
pub struct TextOutline {contours:Vec<Vec<GlyphAnchor>>,advance:f64}
fn valid(p:Vec2)->bool {p.is_finite()&&p.x.abs()<=MAX_COORDINATE&&p.y.abs()<=MAX_COORDINATE}
fn coord(v:f64)->bool {v.is_finite()&&v.abs()<=MAX_COORDINATE}
impl TextOutline {
    pub fn contours(&self)->&[Vec<GlyphAnchor>]{&self.contours}
    pub fn advance(&self)->f64{self.advance}
    pub fn required_ids(&self)->usize{self.contours.iter().map(Vec::len).sum()}
    /// Explicit materialization. Caller supplies document-unique IDs. Nonzero
    /// winding preserves conventional oriented font outlines including holes.
    pub fn to_path(&self,id:GeometryId,ids:&[(VertexId,SegmentId)])->Result<VectorPath,TextError>{
        if self.contours.is_empty(){return Err(TextError::EmptyOutline)}
        if ids.len()!=self.required_ids(){return Err(TextError::IdCount)}
        let mut contours=Vec::with_capacity(self.contours.len());let mut base=0;
        for c in &self.contours {
            let vertices:Vec<_>=c.iter().enumerate().map(|(i,a)|Vertex{id:ids[base+i].0,position:a.position}).collect();
            let segments=c.iter().enumerate().map(|(i,a)|{let j=(i+1)%c.len();CubicSegment{id:ids[base+i].1,from:vertices[i].id,to:vertices[j].id,control1:a.outgoing,control2:c[j].incoming}}).collect();
            contours.push(Contour{closed:true,vertices,segments});base+=c.len();
        }
        VectorPath::new(id,WindingRule::NonZero,contours).map_err(TextError::Path)
    }
}
/// `glyphs` are in visual order; positive advances only. An empty contour set
/// may represent a space. Alignment is by advance, not ink bounds. No hidden
/// substitution: the adapter must resolve missing glyphs before calling.
pub fn compose_text_line(glyphs:&[PositionedGlyph],layout:TextLayout)->Result<TextOutline,TextError>{
    if !valid(layout.origin)||!coord(layout.size)||layout.size<=0.||!coord(layout.units_per_em)||layout.units_per_em<=0.{return Err(TextError::InvalidLayout)}
    if glyphs.len()>MAX_GLYPHS{return Err(TextError::Budget)}
    let scale=layout.size/layout.units_per_em;if !scale.is_finite()||scale<=0.{return Err(TextError::InvalidLayout)}
    let mut count=0usize;let mut total=0usize;let mut width=0.;
    for g in glyphs {
        if !coord(g.advance)||g.advance<0.||!valid(g.offset){return Err(TextError::InvalidGlyph)}
        count=count.checked_add(g.contours.len()).ok_or(TextError::Budget)?;
        if count>MAX_CONTOURS{return Err(TextError::Budget)}
        for c in &g.contours {if c.len()<2{return Err(TextError::InvalidGlyph)}total=total.checked_add(c.len()).ok_or(TextError::Budget)?;if total>MAX_SEGMENTS{return Err(TextError::Budget)}if c.iter().any(|a|![a.position,a.incoming,a.outgoing].into_iter().all(valid)){return Err(TextError::InvalidGlyph)}}
        width+=g.advance*scale;if !coord(width){return Err(TextError::InvalidLayout)}
    }
    let mut x=layout.origin.x-match layout.align{TextAlign::Left=>0.,TextAlign::Center=>width/2.,TextAlign::Right=>width};
    let mut contours=Vec::with_capacity(count);
    for g in glyphs {
        let map=|p:Vec2|Vec2::new(x+(p.x+g.offset.x)*scale,layout.origin.y+(p.y+g.offset.y)*scale);
        for c in &g.contours {let mut out=Vec::with_capacity(c.len());for a in c {let p=GlyphAnchor{position:map(a.position),incoming:map(a.incoming),outgoing:map(a.outgoing)};if ![p.position,p.incoming,p.outgoing].into_iter().all(valid){return Err(TextError::InvalidLayout)}out.push(p);}contours.push(out);}
        x+=g.advance*scale;if !coord(x){return Err(TextError::InvalidLayout)}
    }
    Ok(TextOutline{contours,advance:width})
}
#[cfg(test)]
mod tests {
 use super::*;
 fn a(x:f64,y:f64)->GlyphAnchor{let p=Vec2::new(x,y);GlyphAnchor{position:p,incoming:p,outgoing:p}}
 fn glyph()->PositionedGlyph{PositionedGlyph{advance:100.,offset:Vec2::ZERO,contours:vec![vec![a(0.,0.),a(80.,0.),a(80.,-80.),a(0.,-80.)],vec![a(20.,-20.),a(20.,-60.),a(60.,-60.),a(60.,-20.)]]}}
 fn layout(align:TextAlign)->TextLayout{TextLayout{origin:Vec2::new(100.,100.),size:20.,units_per_em:100.,align}}
 fn ids(n:usize)->Vec<(VertexId,SegmentId)>{(1..=n).map(|i|(VertexId::from_u128(i as u128).unwrap(),SegmentId::from_u128((n+i)as u128).unwrap())).collect()}
 #[test]fn scale_alignment_and_space(){let space=PositionedGlyph{advance:50.,offset:Vec2::ZERO,contours:vec![]};let run=[glyph(),space,glyph()];for (align,x) in [(TextAlign::Left,100.),(TextAlign::Center,75.),(TextAlign::Right,50.)]{let r=compose_text_line(&run,layout(align)).unwrap();assert_eq!(r.advance(),50.);assert_eq!(r.contours()[0][0].position.x,x);assert_eq!(r.contours()[2][0].position.x,x+30.);assert_eq!(r.required_ids(),16);}}
 #[test]fn controls_and_holes_preserved(){let mut g=glyph();g.offset=Vec2::new(10.,-5.);g.contours[0][0].outgoing=Vec2::new(25.,15.);let r=compose_text_line(&[g],layout(TextAlign::Left)).unwrap();let p=r.to_path(GeometryId::from_u128(100).unwrap(),&ids(8)).unwrap();assert_eq!(p.winding(),WindingRule::NonZero);assert_eq!(p.contours().len(),2);assert_eq!(p.contours()[0].segments[0].control1,Vec2::new(107.,102.));assert!(p.validate().is_ok());}
 #[test]fn explicit_ids_and_empty(){let r=compose_text_line(&[glyph()],layout(TextAlign::Left)).unwrap();let id=GeometryId::from_u128(100).unwrap();assert_eq!(r.to_path(id,&[]),Err(TextError::IdCount));let mut i=ids(8);i[1]=i[0];assert!(matches!(r.to_path(id,&i),Err(TextError::Path(_))));assert_eq!(compose_text_line(&[],layout(TextAlign::Left)).unwrap().to_path(id,&[]),Err(TextError::EmptyOutline));}
 #[test]fn invalid_layout_and_glyph(){let mut l=layout(TextAlign::Left);l.units_per_em=0.;assert_eq!(compose_text_line(&[glyph()],l),Err(TextError::InvalidLayout));let mut g=glyph();g.advance=f64::NAN;assert_eq!(compose_text_line(&[g],layout(TextAlign::Left)),Err(TextError::InvalidGlyph));}
 #[test]fn budget(){assert_eq!(compose_text_line(&vec![glyph();MAX_GLYPHS+1],layout(TextAlign::Left)),Err(TextError::Budget));assert_eq!(compose_text_line(&vec![glyph();MAX_CONTOURS/2+1],layout(TextAlign::Left)),Err(TextError::Budget));}
}
