// Pure workload shared by the two browser hosts. No editor dependency.
export function rectAt(i, frame, animated, scene) {
  const t = animated ? frame % scene.period : 0;
  const w=8+i%35,h=8+(i*7)%29;
  return { x:(i*73+t*(1+i%3))%(scene.width-w), y:(i*47+t*(1+i%2))%(scene.height-h), w,h,color:i%scene.palette.length };
}
export function percentile(values,p){
  if(!values.length)return null;
  const sorted=[...values].sort((a,b)=>a-b);
  return sorted[Math.max(0,Math.ceil(p*sorted.length)-1)];
}
export function summarize(values){return {p50:percentile(values,.5),p95:percentile(values,.95),p99:percentile(values,.99)};}
