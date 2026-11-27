use serde::Deserialize;
use std::fmt;

pub const MAX_PIXELS: u64 = 16_777_216;
pub const MAX_RECTS: usize = 100_000;
pub const MAX_PAINT_PIXELS: u64 = 134_217_728;

#[derive(Debug, PartialEq, Eq)]
pub enum RenderError { Invalid(&'static str), Fixture(String), Limit(&'static str), Png(String), Allocation }
impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "render: {self:?}") }
}
impl std::error::Error for RenderError {}

/// Pixel-aligned, opaque sRGB rectangle. Coordinates are top-left, +Y down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolidRect { pub x: i32, pub y: i32, pub width: u32, pub height: u32, pub rgb: [u8; 3] }
/// Ordered, immutable input to a renderer. No UI or document reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderPlan { pub width: u32, pub height: u32, pub background: [u8; 3], pub rects: Vec<SolidRect> }
impl RenderPlan {
    pub fn validate(&self) -> Result<(), RenderError> {
        if self.width == 0 || self.height == 0 { return Err(RenderError::Invalid("empty target")); }
        if u64::from(self.width) * u64::from(self.height) > MAX_PIXELS { return Err(RenderError::Limit("target pixels")); }
        if self.rects.len() > MAX_RECTS { return Err(RenderError::Limit("rectangle count")); }
        let mut work = 0u64;
        for r in &self.rects {
            if let Some((x0,y0,x1,y1)) = self.clip(r) {
                work += u64::from(x1-x0)*u64::from(y1-y0);
                if work > MAX_PAINT_PIXELS { return Err(RenderError::Limit("paint pixels")); }
            }
        }
        Ok(())
    }
    pub(crate) fn clip(&self, r: &SolidRect) -> Option<(u32,u32,u32,u32)> {
        let x0=i64::from(r.x).clamp(0,i64::from(self.width));
        let y0=i64::from(r.y).clamp(0,i64::from(self.height));
        let x1=(i64::from(r.x)+i64::from(r.width)).clamp(0,i64::from(self.width));
        let y1=(i64::from(r.y)+i64::from(r.height)).clamp(0,i64::from(self.height));
        (x1>x0 && y1>y0).then_some((x0 as u32,y0 as u32,x1 as u32,y1 as u32))
    }
}

/// Adapter for the common A01 JSON fixture only; not the future .flush schema.
#[derive(Debug, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub struct LabScene {
    pub schema_version: u32, pub width: u32, pub height: u32,
    pub background: String, pub palette: Vec<String>, pub counts: Vec<u32>,
    pub default_count: u32, pub period: u32, pub fps: u32,
    pub warmup_frames: u32, pub sample_frames: u32,
}
fn rgb(value: &str) -> Result<[u8;3],RenderError> {
    let hex=value.strip_prefix('#').ok_or(RenderError::Invalid("color prefix"))?;
    if hex.len()!=6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(RenderError::Invalid("color RGB hex")); }
    let v=u32::from_str_radix(hex,16).map_err(|_|RenderError::Invalid("color RGB hex"))?;
    Ok([(v>>16) as u8,(v>>8) as u8,v as u8])
}
impl LabScene {
    pub fn from_json(input: &str) -> Result<Self,RenderError> {
        let scene:Self=serde_json::from_str(input).map_err(|e|RenderError::Fixture(e.to_string()))?;
        scene.validate()?; Ok(scene)
    }
    fn validate(&self) -> Result<(),RenderError> {
        if self.schema_version!=1 || self.width<=42 || self.height<=36 || self.period==0 || self.fps==0 || self.sample_frames==0 { return Err(RenderError::Invalid("fixture metadata")); }
        if u64::from(self.width)*u64::from(self.height)>MAX_PIXELS { return Err(RenderError::Limit("target pixels")); }
        if self.palette.is_empty() || self.palette.len()>256 || self.counts.is_empty() || !self.counts.contains(&self.default_count) { return Err(RenderError::Invalid("palette or counts")); }
        if self.counts.iter().any(|&n| n==0 || n as usize>MAX_RECTS) { return Err(RenderError::Limit("fixture count")); }
        rgb(&self.background)?; for c in &self.palette { rgb(c)?; } Ok(())
    }
    pub fn plan(&self,count:u32,frame:u32,animated:bool)->Result<RenderPlan,RenderError> {
        self.validate()?;
        if !self.counts.contains(&count) { return Err(RenderError::Invalid("unsupported fixture count")); }
        let palette=self.palette.iter().map(|s|rgb(s)).collect::<Result<Vec<_>,_>>()?;
        let mut rects=Vec::new(); rects.try_reserve_exact(count as usize).map_err(|_|RenderError::Allocation)?;
        let t=if animated {u64::from(frame%self.period)} else {0};
        for i in 0..u64::from(count) {
            let w=8+i%35; let h=8+(7*i)%29;
            let x=(73*i+t*(1+i%3))%(u64::from(self.width)-w);
            let y=(47*i+t*(1+i%2))%(u64::from(self.height)-h);
            rects.push(SolidRect{x:x as i32,y:y as i32,width:w as u32,height:h as u32,rgb:palette[i as usize%palette.len()]});
        }
        let p=RenderPlan{width:self.width,height:self.height,background:rgb(&self.background)?,rects}; p.validate()?; Ok(p)
    }
}

#[cfg(test)] mod tests {
    use super::*;
    const FIXTURE:&str=include_str!("../../../../fixtures/lab/escena-base.json");
    #[test] fn fixture_and_period(){ let s=LabScene::from_json(FIXTURE).unwrap(); let p=s.plan(100,10,true).unwrap(); assert_eq!(p.rects[1],SolidRect{x:93,y:67,width:9,height:15,rgb:[223,156,54]}); assert_eq!(s.plan(100,0,true),s.plan(100,240,true)); assert_eq!(s.plan(100,0,false),s.plan(100,239,false)); }
    #[test] fn invalid_input(){ let s=LabScene::from_json(FIXTURE).unwrap(); assert!(s.plan(7,0,false).is_err()); assert!(LabScene::from_json(&FIXTURE.replace("#191919","#gggggg")).is_err()); assert!(LabScene::from_json(&FIXTURE.replace("960","0")).is_err()); }
    #[test] fn limits(){ let p=RenderPlan{width:u32::MAX,height:10,background:[0;3],rects:vec![]}; assert!(matches!(p.validate(),Err(RenderError::Limit(_)))); let r=SolidRect{x:0,y:0,width:4096,height:4096,rgb:[0;3]}; let p=RenderPlan{width:4096,height:4096,background:[0;3],rects:vec![r;9]}; assert!(matches!(p.validate(),Err(RenderError::Limit(_)))); }
}
