// Ordinary doubled-coordinate i64-style segment intersection. This does not
// evaluate circuit gates or use the compiler's orientation arithmetic.
const cross=(a,b,c)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
const on=(a,b,p)=>cross(a,b,p)===0&&Math.min(a[0],b[0])<=p[0]&&p[0]<=Math.max(a[0],b[0])&&Math.min(a[1],b[1])<=p[1]&&p[1]<=Math.max(a[1],b[1]);
function intersects(a,b,c,d) {
  const p=cross(a,b,c),q=cross(a,b,d),r=cross(c,d,a),s=cross(c,d,b);
  return (p===0&&on(a,b,c))||(q===0&&on(a,b,d))||(r===0&&on(c,d,a))||(s===0&&on(c,d,b))||(((p<0&&q>0)||(p>0&&q<0))&&((r<0&&s>0)||(r>0&&s<0)));
}
export function visible(walls,alice,bob) {
  if (alice===bob) return true;
  const point=p=>[2*(p&15)+1,2*(p>>>4)+1],a=point(alice),b=point(bob);
  return !walls.some(w=>intersects(a,b,[2*w[0],2*w[1]],[2*w[2],2*w[3]]));
}

// Ordinary signed coordinate differences on the unsigned 4-bit coordinates.
// There is no wrapping subtraction and no LOS geometry in this predicate.
export function proximity(alice,bob,radius) {
  return Math.abs((alice&15)-(bob&15))<=radius&&Math.abs((alice>>>4)-(bob>>>4))<=radius;
}
