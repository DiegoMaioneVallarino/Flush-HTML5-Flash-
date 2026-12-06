use crate::AnimationError;
use std::cmp::Ordering;
/// Nonnegative, reduced rational seconds. Bounded components are exactly representable
/// in JS; cross products are calculated in u128. Signed deltas/remapping are deferred.
pub const MAX_TIME_PART:u64=1_000_000_000_000;
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[cfg_attr(feature="serde",serde(deny_unknown_fields))]
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct Time { numerator:u64, denominator:u64 }
fn gcd(mut a:u128,mut b:u128)->u128{while b!=0{let r=a%b;a=b;b=r;}a}
impl Time {
 pub const ZERO:Self=Self{numerator:0,denominator:1};
 fn reduced(n:u128,d:u128)->Result<Self,AnimationError>{if d==0{return Err(AnimationError::InvalidTime)}let g=gcd(n,d);let(n,d)=(n/g,d/g);if n>MAX_TIME_PART as u128||d>MAX_TIME_PART as u128{return Err(AnimationError::OutOfRange)}Ok(Self{numerator:n as u64,denominator:d as u64})}
 pub fn new(n:u64,d:u64)->Result<Self,AnimationError>{Self::reduced(n as u128,d as u128)}
 pub fn valid(self)->bool{Self::new(self.numerator,self.denominator)==Ok(self)}
 pub fn numerator(self)->u64{self.numerator} pub fn denominator(self)->u64{self.denominator}
 pub fn from_frame(frame:u64,fps_n:u64,fps_d:u64)->Result<Self,AnimationError>{if fps_n==0||fps_d==0{return Err(AnimationError::InvalidTime)}Self::reduced(frame as u128*fps_d as u128,fps_n as u128)}
 pub fn frame_floor(self,fps_n:u64,fps_d:u64)->Result<u64,AnimationError>{if !self.valid()||fps_n==0||fps_d==0{return Err(AnimationError::InvalidTime)}u64::try_from(self.numerator as u128*fps_n as u128/(self.denominator as u128*fps_d as u128)).map_err(|_|AnimationError::OutOfRange)}
 /// Compare time to a positive scene duration without truncating to a frame.
 pub fn before_duration(self,n:u64,d:u64)->bool{self.valid()&&d!=0&&(self.numerator as u128*d as u128)<(n as u128*self.denominator as u128)}
 pub(crate) fn fraction_between(self,a:Self,b:Self)->f64{let x=self.numerator as u128*a.denominator as u128-a.numerator as u128*self.denominator as u128;let y=b.numerator as u128*a.denominator as u128-a.numerator as u128*b.denominator as u128;(x as f64/y as f64)*(b.denominator as f64/self.denominator as f64)}
}
impl Ord for Time{fn cmp(&self,b:&Self)->Ordering{(self.numerator as u128*b.denominator as u128).cmp(&(b.numerator as u128*self.denominator as u128)).then_with(||self.numerator.cmp(&b.numerator)).then_with(||self.denominator.cmp(&b.denominator))}}
impl PartialOrd for Time{fn partial_cmp(&self,b:&Self)->Option<Ordering>{Some(self.cmp(b))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ntsc_roundtrip(){let t=Time::from_frame(1001,30000,1001).unwrap();assert_eq!(t,Time::new(1002001,30000).unwrap());assert_eq!(t.frame_floor(30000,1001),Ok(1001));}
 #[test]fn exact_order_and_reduction(){assert_eq!(Time::new(2,4),Time::new(1,2));assert!(Time::new(1,3).unwrap()<Time::new(2,5).unwrap());assert_eq!(Time::new(0,7),Ok(Time::ZERO));assert!(!Time::new(2,1).unwrap().before_duration(2,1));}
 #[test]fn invalid_time(){assert!(Time::new(1,0).is_err());assert!(Time::from_frame(1,0,1).is_err());assert!(Time::new(MAX_TIME_PART+1,1).is_err());assert!(!Time{numerator:2,denominator:4}.valid());}
}
