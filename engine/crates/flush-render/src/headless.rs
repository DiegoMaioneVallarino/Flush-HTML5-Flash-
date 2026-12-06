use std::io::Write;
use crate::plan::{RenderPlan,RenderError};

/// CPU oracle: RGBA8 opaque sRGB, row-major, later rectangles overwrite earlier.
/// No antialiasing or alpha blending: this is the deliberately restricted A01 subset.
pub fn render_rgba(plan:&RenderPlan)->Result<Vec<u8>,RenderError> {
    plan.validate()?;
    let len=(u64::from(plan.width)*u64::from(plan.height)*4) as usize;
    let mut pixels=Vec::new(); pixels.try_reserve_exact(len).map_err(|_|RenderError::Allocation)?;
    let bg=[plan.background[0],plan.background[1],plan.background[2],255];
    for _ in 0..len/4 { pixels.extend_from_slice(&bg); }
    let stride=plan.width as usize*4;
    for r in &plan.rects {
        if let Some((x0,y0,x1,y1))=plan.clip(r) {
            let color=[r.rgb[0],r.rgb[1],r.rgb[2],255];
            for y in y0..y1 {
                let row=y as usize*stride;
                for px in pixels[row+x0 as usize*4..row+x1 as usize*4].chunks_exact_mut(4) { px.copy_from_slice(&color); }
            }
        }
    }
    Ok(pixels)
}

/// Encode an independent PNG, not a screenshot of the GUI.
pub fn write_png<W:Write>(plan:&RenderPlan,out:W)->Result<(),RenderError> {
    let pixels=render_rgba(plan)?;
    write_rgba_png(plan.width,plan.height,&pixels,out)
}

/// Encode a checked RGBA8 buffer, including transparent pixels.
pub fn write_rgba_png<W:Write>(width:u32,height:u32,pixels:&[u8],out:W)->Result<(),RenderError>{
    let count=u64::from(width)*u64::from(height);if count==0||count>crate::MAX_PIXELS||pixels.len() as u64!=count*4{return Err(RenderError::Invalid("RGBA dimensions"));}
    let mut encoder=png::Encoder::new(out,width,height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer=encoder.write_header().map_err(|e|RenderError::Png(e.to_string()))?;
    writer.write_image_data(pixels).map_err(|e|RenderError::Png(e.to_string()))?;
    writer.finish().map_err(|e|RenderError::Png(e.to_string()))
}

#[cfg(test)] mod tests {
    use super::*; use crate::SolidRect;
    #[test] fn order_clip_and_background(){
        let p=RenderPlan{width:3,height:2,background:[1,2,3],rects:vec![SolidRect{x:-1,y:0,width:3,height:2,rgb:[10,20,30]},SolidRect{x:1,y:0,width:1,height:1,rgb:[90,80,70]},SolidRect{x:i32::MAX,y:0,width:u32::MAX,height:1,rgb:[0;3]}]};
        assert_eq!(render_rgba(&p).unwrap(),vec![10,20,30,255,90,80,70,255,1,2,3,255,10,20,30,255,10,20,30,255,1,2,3,255]);
    }
    #[test] fn png_roundtrip(){ let p=RenderPlan{width:2,height:2,background:[4,5,6],rects:vec![]}; let mut out=Vec::new();write_png(&p,&mut out).unwrap();let decoder=png::Decoder::new(std::io::Cursor::new(out)); let mut reader=decoder.read_info().unwrap();let mut buf=vec![0;reader.output_buffer_size()];let info=reader.next_frame(&mut buf).unwrap();assert_eq!(&buf[..info.buffer_size()],render_rgba(&p).unwrap().as_slice()); }
}
