//! Scalar form of the authored curve sampler, without a temporary heap vector.
pub fn scalar(times:&[f32],values:&[f32],fallback:f32,t:f32)->f32{
 if values.is_empty()||times.len()!=values.len(){return fallback;}
 let b=times.partition_point(|x|*x<t).min(times.len()-1);
 if b==0{return values[0];}
 let a=b-1;let f=((t-times[a])/(times[b]-times[a]).max(0.00001)).clamp(0.,1.);
 values[a]+(values[b]-values[a])*f
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn authored_curves_preserve_endpoints_interpolation_and_fallback(){
  for(t,expected)in [(-1.,2.),(0.,2.),(0.25,3.),(0.5,4.),(0.75,2.),(1.,0.),(2.,0.)]{assert_eq!(scalar(&[0.,0.5,1.],&[2.,4.,0.],9.,t),expected);}
  assert_eq!(scalar(&[],&[],7.,0.5),7.);assert_eq!(scalar(&[0.],&[1.,2.],7.,0.5),7.);
  assert_eq!(scalar(&[0.],&[3.],7.,1.),3.);assert!(scalar(&[0.,0.],&[1.,2.],7.,0.).is_finite());
 }
}
