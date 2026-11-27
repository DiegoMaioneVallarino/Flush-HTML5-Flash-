use crate::{Affine2, MathError, Vec2};
/// Axis-aligned finite bounds. Empty geometry uses Option<Bounds>, not infinities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds { min:Vec2, max:Vec2 }
impl Bounds {
    pub fn new(min:Vec2,max:Vec2)->Result<Self,MathError> {
        if !min.is_finite() || !max.is_finite() || !(max.x-min.x).is_finite() || !(max.y-min.y).is_finite() { return Err(MathError::NonFinite); }
        if min.x>max.x || min.y>max.y { return Err(MathError::InvalidBounds); }
        Ok(Self { min,max })
    }
    pub fn min(self)->Vec2 { self.min }
    pub fn max(self)->Vec2 { self.max }
    pub fn size(self)->Vec2 { Vec2::new(self.max.x-self.min.x,self.max.y-self.min.y) }
    pub fn center(self)->Vec2 { Vec2::new(self.min.x+self.size().x/2.0,self.min.y+self.size().y/2.0) }
    pub fn from_points(points:impl IntoIterator<Item=Vec2>)->Result<Option<Self>,MathError> {
        let mut result:Option<Self>=None;
        for p in points { let b=Self::new(p,p)?;result=Some(match result { Some(r)=>r.union(b)?,None=>b }); }
        Ok(result)
    }
    pub fn union(self,b:Self)->Result<Self,MathError> { Self::new(Vec2::new(self.min.x.min(b.min.x),self.min.y.min(b.min.y)),Vec2::new(self.max.x.max(b.max.x),self.max.y.max(b.max.y))) }
    pub fn intersection(self,b:Self)->Option<Self> { Self::new(Vec2::new(self.min.x.max(b.min.x),self.min.y.max(b.min.y)),Vec2::new(self.max.x.min(b.max.x),self.max.y.min(b.max.y))).ok() }
    pub fn contains(self,p:Vec2)->bool { p.is_finite() && p.x>=self.min.x && p.x<=self.max.x && p.y>=self.min.y && p.y<=self.max.y }
    pub fn transformed(self,m:Affine2)->Result<Self,MathError> {
        let corners=[self.min,Vec2::new(self.max.x,self.min.y),self.max,Vec2::new(self.min.x,self.max.y)];
        let mut transformed=[Vec2::ZERO;4];for (i,p) in corners.into_iter().enumerate() { transformed[i]=m.transform_point(p)?; }
        Self::from_points(transformed)?.ok_or(MathError::InvalidBounds)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bounds_rotation_all_corners() { let b=Bounds::new(Vec2::ZERO,Vec2::new(10.0,20.0)).unwrap();let t=b.transformed(Affine2::rotation(std::f64::consts::FRAC_PI_2).unwrap()).unwrap();assert!((t.min().x+20.0).abs()<1e-9);assert!((t.size().x-20.0).abs()<1e-9);assert!((t.size().y-10.0).abs()<1e-9); }
    #[test] fn set_operations() { let a=Bounds::new(Vec2::ZERO,Vec2::new(10.0,10.0)).unwrap();let b=Bounds::new(Vec2::new(5.0,5.0),Vec2::new(15.0,15.0)).unwrap();assert_eq!(a.union(b).unwrap().size(),Vec2::new(15.0,15.0));assert_eq!(a.intersection(b).unwrap().size(),Vec2::new(5.0,5.0));assert!(a.contains(Vec2::ZERO)); }
    #[test] fn invalid_empty_and_overflow() { assert_eq!(Bounds::from_points([]).unwrap(),None);assert!(Bounds::new(Vec2::ONE,Vec2::ZERO).is_err());assert!(Bounds::new(Vec2::new(-f64::MAX,0.0),Vec2::new(f64::MAX,0.0)).is_err());assert!(Bounds::from_points([Vec2::new(f64::NAN,0.0)]).is_err()); }
}
