//! EXP-002 job admission. No document mutation or history entry; destination is host-owned.
use flush_animation::Time;
use flush_document::SceneSettings;
pub fn sequence_range(settings:SceneSettings,first:u64,last:u64)->Result<(), &'static str>{
 if last<first||last-first>=600{return Err("invalid frame range (maximum 600 frames)");}
 let t=Time::from_frame(last,settings.fps.numerator(),settings.fps.denominator()).map_err(|_|"invalid frame time")?;
 if !t.before_duration(settings.duration.numerator(),settings.duration.denominator()){return Err("frame outside scene");}Ok(())
}
