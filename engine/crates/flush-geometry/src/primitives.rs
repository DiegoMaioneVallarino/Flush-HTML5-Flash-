//! Editable rectangle, local origin at top left. Radii TL, TR, BR, BL.
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Rectangle {pub width:f64,pub height:f64,pub radii:[f64;4]}
impl Rectangle {
 pub fn valid(self)->bool{self.width.is_finite()&&self.height.is_finite()&&self.width>0.0&&self.height>0.0&&self.width<=1e9&&self.height<=1e9&&self.radii.iter().all(|r|r.is_finite()&&*r>=0.0&&*r<=1e9)}
 /// Common scale preserves proportions when adjacent corners overlap.
 pub fn effective_radii(self)->Option<[f64;4]>{if !self.valid(){return None;}let [a,b,c,d]=self.radii;let mut k=1.0_f64;for (edge,sum) in [(self.width,a+b),(self.height,b+c),(self.width,c+d),(self.height,d+a)]{if sum>0.0{k=k.min(edge/sum);}}Some(self.radii.map(|r|r*k))}
 pub fn svg_path(self)->Option<String>{let [a,b,c,d]=self.effective_radii()?;let w=self.width;let h=self.height;Some(format!("M {a} 0 H {} A {b} {b} 0 0 1 {w} {b} V {} A {c} {c} 0 0 1 {} {h} H {d} A {d} {d} 0 0 1 0 {} V {a} A {a} {a} 0 0 1 {a} 0 Z",w-b,h-c,w-c,h-d))}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn normalize(){let r=Rectangle{width:20.,height:10.,radii:[10.;4]};assert_eq!(r.effective_radii(),Some([5.;4]));assert!(r.svg_path().unwrap().ends_with('Z'));}
#[test]fn reject(){for w in [0.,-1.,f64::NAN,f64::INFINITY]{assert!(!Rectangle{width:w,height:1.,radii:[0.;4]}.valid());}assert!(Rectangle{width:1.,height:1.,radii:[-1.;4]}.svg_path().is_none());}
}
