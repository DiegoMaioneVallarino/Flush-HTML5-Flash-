//! Deliberately narrow, non-resolving SVG reader. All-or-nothing: no active
//! content, CSS, external resources, XML entities, nested trees or silent loss.
use flush_geometry::{Contour,CubicSegment,VectorPath,Vertex,WindingRule,MAX_COORDINATE,MAX_CONTOURS,MAX_SEGMENTS};
use flush_geometry::interchange::{VectorArtwork,VectorItem,InterchangeError,MAX_SVG_BYTES,MAX_SVG_ITEMS};
use flush_types::{Color,GeometryId,VertexId,SegmentId,Vec2,Paint,StrokeSpec,LineCap,LineJoin};
use std::collections::BTreeMap;

type E=InterchangeError;
type R<T>=Result<T,E>;
fn error(reason:&'static str)->E{E::new(None,reason)}
fn number(s:&str)->R<f64>{let n=s.parse::<f64>().map_err(|_|error("invalid number"))?;if n.abs()<=MAX_COORDINATE{Ok(n)}else{Err(error("number limit"))}}
fn alpha(s:&str)->R<f64>{let n=number(s)?;if (0. ..=1.).contains(&n){Ok(n)}else{Err(error("opacity range"))}}

// XML-like subset: only explicitly whitelisted element and attribute names.
// No entity decoding, processing instructions, escapes or namespace resolution.
struct Tag<'a>{name:&'a str,attrs:BTreeMap<&'a str,&'a str>,closed:bool}
fn name(s:&str)->usize{s.bytes().take_while(|b|b.is_ascii_alphanumeric()||*b==b'-'||*b==b'_').count()}
fn ws(s:&str)->&str{s.trim_start_matches(|c:char|c.is_ascii_whitespace())}
fn tag<'a>(source:&mut &'a str)->R<Tag<'a>>{
    let mut s=ws(*source).strip_prefix('<').ok_or_else(||error("expected element"))?;
    let n=name(s);if n==0{return Err(error("invalid element"));}let kind=&s[..n];s=&s[n..];let mut attrs=BTreeMap::new();
    loop{
        let t=ws(s);if let Some(rest)=t.strip_prefix("/>"){*source=rest;return Ok(Tag{name:kind,attrs,closed:true});}
        if let Some(rest)=t.strip_prefix('>'){*source=rest;return Ok(Tag{name:kind,attrs,closed:false});}
        if t.len()==s.len(){return Err(error("attribute separator"));}s=t;
        let n=name(s);if n==0{return Err(error("invalid attribute"));}let key=&s[..n];s=ws(&s[n..]);
        s=ws(s.strip_prefix('=').ok_or_else(||error("expected equals"))?);
        let quote=s.as_bytes().first().copied().filter(|b|*b==b'\''||*b==b'"').ok_or_else(||error("quoted attribute required"))?;
        s=&s[1..];let end=s.bytes().position(|b|b==quote).ok_or_else(||error("unclosed attribute"))?;
        let value=&s[..end];if value.contains('<')||attrs.insert(key,value).is_some(){return Err(error("invalid or duplicate attribute"));}s=&s[end+1..];
        if attrs.len()>24{return Err(error("attribute budget"));}
    }
}
fn end_tag<'a>(source:&mut &'a str,name:&str)->R<()>{let s=ws(*source).strip_prefix("</").and_then(|s|s.strip_prefix(name)).ok_or_else(||error("expected closing element"))?;*source=ws(s).strip_prefix('>').ok_or_else(||error("invalid closing element"))?;Ok(())}
fn take<'a>(a:&mut BTreeMap<&'a str,&'a str>,key:&str,default:&'a str)->&'a str{a.remove(key).unwrap_or(default)}
fn required<'a>(a:&mut BTreeMap<&'a str,&'a str>,key:&str)->R<&'a str>{a.remove(key).ok_or_else(||error("missing required attribute"))}

#[derive(Clone,Copy,Debug)]enum Tok{Cmd(u8),Num(f64)}
fn tokens(s:&str)->R<Vec<Tok>>{
    let b=s.as_bytes();let mut i=0;let mut out=Vec::new();let mut comma=false;
    while i<b.len(){
        if b[i].is_ascii_whitespace(){i+=1;continue;}
        if b[i]==b','{if comma||!matches!(out.last(),Some(Tok::Num(_))){return Err(error("invalid comma"));}comma=true;i+=1;continue;}
        if b[i].is_ascii_alphabetic(){if comma{return Err(error("comma before command"));}out.push(Tok::Cmd(b[i]));i+=1;}
        else{
            let start=i;if matches!(b[i],b'+'|b'-'){i+=1;}
            let mut digits=0;while i<b.len()&&b[i].is_ascii_digit(){i+=1;digits+=1;}
            if i<b.len()&&b[i]==b'.'{i+=1;while i<b.len()&&b[i].is_ascii_digit(){i+=1;digits+=1;}}
            if digits==0{return Err(error("invalid numeric token"));}
            if i<b.len()&&matches!(b[i],b'e'|b'E'){i+=1;if i<b.len()&&matches!(b[i],b'+'|b'-'){i+=1;}let j=i;while i<b.len()&&b[i].is_ascii_digit(){i+=1;}if j==i{return Err(error("invalid exponent"));}}
            out.push(Tok::Num(number(&s[start..i])?));comma=false;
        }
        if out.len()>MAX_SEGMENTS*8+MAX_CONTOURS*4{return Err(error("token budget"));}
    }
    if comma{return Err(error("trailing comma"));}Ok(out)
}
fn nums(s:&str)->R<Vec<f64>>{tokens(s)?.into_iter().map(|t|match t{Tok::Num(v)=>Ok(v),_=>Err(error("expected numeric list"))}).collect()}
fn matrix(s:&str)->R<[f64;6]>{let s=s.trim().strip_prefix("matrix(").and_then(|v|v.strip_suffix(')')).ok_or_else(||error("only matrix transform supported"))?;nums(s)?.try_into().map_err(|_|error("matrix arity"))}
fn paint(s:&str,opacity:f64)->R<Paint>{
    if s=="none"{return Ok(Paint::None);}
    let rgb=match s{"black"=>[0,0,0],"white"=>[255,255,255],_=>{
        let h=s.strip_prefix('#').ok_or_else(||error("only hex, black, white or none paint supported"))?;
        if !h.bytes().all(|b|b.is_ascii_hexdigit()){return Err(error("invalid color"));}
        match h.len(){3=>[0,1,2].map(|i|u8::from_str_radix(&h[i..i+1],16).unwrap()*17),6=>[0,2,4].map(|i|u8::from_str_radix(&h[i..i+2],16).unwrap()),_=>return Err(error("hex color length"))}
    }};Ok(Paint::Solid(Color{r:rgb[0] as f64/255.,g:rgb[1] as f64/255.,b:rgb[2] as f64/255.,a:opacity}))
}
// IDs are detached allocations. Caller supplies a fresh namespace start and
// commits the returned next ID only after successful document insertion.
struct Ids(u128);
impl Ids{fn next(&mut self)->R<u128>{let n=self.0;if n==0{return Err(error("nil ID"));}self.0=n.checked_add(1).ok_or_else(||error("ID exhaustion"))?;Ok(n)}fn vertex(&mut self,p:Vec2)->R<Vertex>{Ok(Vertex{id:VertexId::from_u128(self.next()?).map_err(|_|error("vertex ID"))?,position:p})}fn segment(&mut self)->R<SegmentId>{SegmentId::from_u128(self.next()?).map_err(|_|error("segment ID"))}}
fn at(t:&[Tok],i:&mut usize)->R<f64>{match t.get(*i){Some(Tok::Num(v))=>{*i+=1;Ok(*v)},_=>Err(error("path command arity"))}}
fn point(t:&[Tok],i:&mut usize,base:Vec2)->R<Vec2>{let p=Vec2::new(at(t,i)?+base.x,at(t,i)?+base.y);if p.x.abs()<=MAX_COORDINATE&&p.y.abs()<=MAX_COORDINATE{Ok(p)}else{Err(error("point limit"))}}
fn finish(c:&mut Option<Contour>,out:&mut Vec<Contour>)->R<()>{if let Some(c)=c.take(){if c.vertices.len()<2{return Err(error("empty or single-anchor subpath"));}if out.len()>=MAX_CONTOURS{return Err(error("contour budget"));}out.push(c);}Ok(())}
fn path_data(data:&str,ids:&mut Ids,winding:WindingRule)->R<VectorPath>{
    let t=tokens(data)?;let mut i=0;let mut cmd=None;let mut contours=Vec::new();let mut c:Option<Contour>=None;let mut current=Vec2::ZERO;let mut total=0;
    while i<t.len(){
        if let Tok::Cmd(k)=t[i]{cmd=Some(k);i+=1;}
        let k=cmd.ok_or_else(||error("expected path command"))?;let upper=k.to_ascii_uppercase();let base=if k.is_ascii_lowercase(){current}else{Vec2::ZERO};
        match upper{
            b'M'=>{finish(&mut c,&mut contours)?;current=point(&t,&mut i,base)?;c=Some(Contour{closed:false,vertices:vec![ids.vertex(current)?],segments:vec![]});cmd=Some(if k==b'm'{b'l'}else{b'L'});}
            b'Z'=>{let row=c.as_mut().ok_or_else(||error("close without subpath"))?;if row.vertices.len()<2{return Err(error("empty close"));}let first=row.vertices[0];let last=*row.vertices.last().unwrap();
                if first.position==last.position{row.vertices.pop();row.segments.last_mut().unwrap().to=first.id;}else{total+=1;row.segments.push(CubicSegment::line(ids.segment()?,last,first));}
                row.closed=true;current=first.position;finish(&mut c,&mut contours)?;cmd=None;
            }
            b'L'|b'H'|b'V'|b'C'|b'Q'=>{
                let row=c.as_mut().ok_or_else(||error("path must start with move; move required after close"))?;let from=*row.vertices.last().unwrap();
                let mut controls=None;let mut quadratic=None;
                let p=match upper{b'H'=>Vec2::new(at(&t,&mut i)?+base.x,current.y),b'V'=>Vec2::new(current.x,at(&t,&mut i)?+base.y),b'C'=>{controls=Some((point(&t,&mut i,base)?,point(&t,&mut i,base)?));point(&t,&mut i,base)?},b'Q'=>{quadratic=Some(point(&t,&mut i,base)?);point(&t,&mut i,base)?},_=>point(&t,&mut i,base)?};
                if p.x.abs()>MAX_COORDINATE||p.y.abs()>MAX_COORDINATE{return Err(error("point limit"));}let to=ids.vertex(p)?;let id=ids.segment()?;
                let seg=if let Some((control1,control2))=controls{CubicSegment{id,from:from.id,to:to.id,control1,control2}}else if let Some(q)=quadratic{CubicSegment::quadratic(id,from,q,to)}else{CubicSegment::line(id,from,to)};
                row.segments.push(seg);row.vertices.push(to);current=p;total+=1;
            }
            _=>return Err(error("unsupported path command")),
        }
        if total>MAX_SEGMENTS{return Err(error("segment budget"));}
    }
    finish(&mut c,&mut contours)?;VectorPath::new(GeometryId::from_u128(ids.next()?).map_err(|_|error("geometry ID"))?,winding,contours).map_err(|_|error("invalid canonical path"))
}
fn shape(mut tag:Tag<'_>,ids:&mut Ids)->R<VectorItem>{
    let a=&mut tag.attrs;let fill=paint(take(a,"fill","black"),alpha(take(a,"fill-opacity","1"))?)?;
    let stroke=StrokeSpec{paint:paint(take(a,"stroke","none"),alpha(take(a,"stroke-opacity","1"))?)?,width:number(take(a,"stroke-width","1"))?,cap:match take(a,"stroke-linecap","butt"){"butt"=>LineCap::Butt,"round"=>LineCap::Round,"square"=>LineCap::Square,_=>return Err(error("unsupported cap"))},join:match take(a,"stroke-linejoin","miter"){"miter"=>LineJoin::Miter,"round"=>LineJoin::Round,"bevel"=>LineJoin::Bevel,_=>return Err(error("unsupported join"))}};
    if number(take(a,"stroke-miterlimit","4"))?!=4.{return Err(error("non-default miter limit"));}
    let opacity=alpha(take(a,"opacity","1"))?;let winding=match take(a,"fill-rule","nonzero"){"nonzero"=>WindingRule::NonZero,"evenodd"=>WindingRule::EvenOdd,_=>return Err(error("unsupported fill rule"))};
    let matrix=match a.remove("transform"){Some(s)=>matrix(s)?,None=>[1.,0.,0.,1.,0.,0.]};
    let data=match tag.name{
        "path"=>required(a,"d")?.to_string(),
        "rect"=>{let x=number(take(a,"x","0"))?;let y=number(take(a,"y","0"))?;let w=number(required(a,"width")?)?;let h=number(required(a,"height")?)?;if w<=0.||h<=0.{return Err(error("invalid rectangle"));}format!("M {x} {y} H {} V {} H {x} Z",x+w,y+h)},
        "line"=>format!("M {} {} L {} {}",number(take(a,"x1","0"))?,number(take(a,"y1","0"))?,number(take(a,"x2","0"))?,number(take(a,"y2","0"))?),
        "polygon"|"polyline"=>{let n=nums(required(a,"points")?)?;if n.len()%2!=0||n.len()<(if tag.name=="polygon"{6}else{4}){return Err(error("invalid points"));}let mut s=format!("M {} {}",n[0],n[1]);for p in n[2..].chunks_exact(2){s.push_str(&format!(" L {} {}",p[0],p[1]));}if tag.name=="polygon"{s.push_str(" Z");}s},
        _=>return Err(error("unsupported shape")),
    };
    if !a.is_empty(){return Err(error("unsupported shape attribute"));}
    let path=path_data(&data,ids,winding)?;Ok(VectorItem{path,fill:if tag.name=="line"{Paint::None}else{fill},stroke,opacity,matrix})
}
/// Read an entire SVG subset, returning detached artwork and next unused ID.
/// No caller state or filesystem is changed on failure. IDs need not match SVG IDs.
pub fn import_svg(source:&str,first_id:u128)->R<(VectorArtwork,u128)>{
    if source.len()>MAX_SVG_BYTES||first_id==0{return Err(error("input budget or nil ID"));}
    if !source.is_ascii()||source.bytes().any(|b|b<32&&!matches!(b,b'\t'|b'\n'|b'\r'))||source.contains('&')||source.contains("<!"){return Err(error("unsupported XML content"));}
    let mut s=ws(source);if let Some(rest)=s.strip_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"){s=ws(rest);}
    let mut root=tag(&mut s)?;if root.name!="svg"||root.closed||required(&mut root.attrs,"xmlns")?!="http://www.w3.org/2000/svg"{return Err(error("SVG root required"));}
    let width=number(required(&mut root.attrs,"width")?)?;let height=number(required(&mut root.attrs,"height")?)?;
    if let Some(v)=root.attrs.remove("viewBox"){if nums(v)?!=vec![0.,0.,width,height]{return Err(error("only matching zero-origin viewBox supported"));}}
    if !root.attrs.is_empty(){return Err(error("unsupported root attribute"));}
    let mut ids=Ids(first_id);let mut items=Vec::new();let mut total=0;
    while !ws(s).starts_with("</"){
        let i=items.len();if i>=MAX_SVG_ITEMS{return Err(error("item budget"));}let mut item=tag(&mut s).map_err(|mut e|{e.item=Some(i);e})?;let name=item.name;if !item.closed{end_tag(&mut s,name).map_err(|mut e|{e.item=Some(i);e})?;item.closed=true;}
        let item=shape(item,&mut ids).map_err(|mut e|{e.item=Some(i);e})?;total+=item.path.contours().iter().map(|c|c.segments.len()).sum::<usize>();if total>MAX_SEGMENTS{return Err(E::new(Some(i),"segment budget"));}items.push(item);
    }
    end_tag(&mut s,"svg")?;if !ws(s).is_empty(){return Err(error("trailing content"));}
    let artwork=VectorArtwork{width,height,items};artwork.validate()?;Ok((artwork,ids.0))
}
