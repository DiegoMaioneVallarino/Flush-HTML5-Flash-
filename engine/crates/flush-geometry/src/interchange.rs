//! Detached static vector artwork. No document ownership, animation or implicit baking.
use crate::{VectorPath, MAX_SEGMENTS, MAX_COORDINATE};
use flush_types::{Paint, StrokeSpec};
use std::collections::BTreeSet;

pub const MAX_SVG_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_SVG_ITEMS: usize = 1024;
#[derive(Debug, Clone, PartialEq)]
pub struct VectorItem {
    pub path: VectorPath,
    pub fill: Paint,
    pub stroke: StrokeSpec,
    pub opacity: f64,
    /// SVG affine order a,b,c,d,e,f; local geometry is not baked.
    pub matrix: [f64; 6],
}
#[derive(Debug, Clone, PartialEq)]
pub struct VectorArtwork { pub width: f64, pub height: f64, pub items: Vec<VectorItem> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterchangeError { pub item: Option<usize>, pub reason: &'static str }
impl InterchangeError {
    pub fn new(item: Option<usize>, reason: &'static str) -> Self { Self { item, reason } }
}
impl std::fmt::Display for InterchangeError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"SVG subset: {:?}: {}",self.item,self.reason) }
}
impl std::error::Error for InterchangeError {}
impl VectorArtwork {
    pub fn validate(&self) -> Result<(), InterchangeError> {
        let err=|reason|InterchangeError::new(None,reason);
        if ![self.width,self.height].iter().all(|v| *v>0. && *v<=MAX_COORDINATE) {return Err(err("invalid viewport"));}
        if self.items.len()>MAX_SVG_ITEMS {return Err(err("item budget"));}
        let mut ids=BTreeSet::new(); let mut total=0;
        for (i,item) in self.items.iter().enumerate() {
            let err=|reason|InterchangeError::new(Some(i),reason);
            item.path.validate().map_err(|_|err("invalid path"))?;
            if !ids.insert(item.path.id()) {return Err(err("duplicate geometry ID"));}
            total+=item.path.contours().iter().map(|c|c.segments.len()).sum::<usize>();
            if total>MAX_SEGMENTS {return Err(err("segment budget"));}
            if matches!(item.fill,Paint::Gradient(_))||matches!(item.stroke.paint,Paint::Gradient(_)) {return Err(err("gradient unsupported"));}
            if !item.fill.is_valid()||!item.stroke.is_valid()||item.stroke.width>MAX_COORDINATE||!(0. ..=1.).contains(&item.opacity) {return Err(err("invalid appearance"));}
            let [a,b,c,d,_,_]=item.matrix;
            if !item.matrix.iter().all(|v|v.abs()<=MAX_COORDINATE)||(a*d-b*c).abs()<1e-12 {return Err(err("invalid or singular matrix"));}
        }
        Ok(())
    }
}
