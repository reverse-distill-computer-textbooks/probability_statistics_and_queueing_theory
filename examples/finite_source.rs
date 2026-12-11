//! Stationary finite-source repair model and the distribution seen by failures.
pub fn stationary(n: usize, c: usize, fail: f64, repair: f64) -> Result<Vec<f64>, &'static str> {
    if c == 0 || c > n || n > 10_000 { return Err("invalid population or repairers"); }
    if !fail.is_finite() || !repair.is_finite() || fail <= 0.0 || repair <= 0.0
       || fail > 1e100 || repair > 1e100 { return Err("invalid rates"); }
    let ratio = fail.ln() - repair.ln();
    let mut weights: Vec<f64> = Vec::with_capacity(n+1);
    weights.push(0.0);
    for i in 1..=n {
        weights.push(weights[i-1] + ((n-i+1) as f64).ln() - (i.min(c) as f64).ln() + ratio);
    }
    let top = weights.iter().copied().fold(0.0, f64::max);
    for v in &mut weights { *v = (*v-top).exp(); }
    let total: f64 = weights.iter().sum();
    for v in &mut weights { *v /= total; }
    Ok(weights)
}

pub fn views(n: usize, c: usize, fail: f64, repair: f64) -> Result<(f64,f64,f64), &'static str> {
    let p = stationary(n,c,fail,repair)?;
    let a: Vec<f64> = p.iter().enumerate().map(|(i,&v)| (n-i) as f64*v).collect();
    let active: f64 = a.iter().sum();
    if active == 0.0 { return Err("availability underflow; rescale model parameters"); }
    Ok((p[c..].iter().sum(),a[c..].iter().sum::<f64>()/active,fail*active))
}

fn main() {
    println!("population repairers time_busy arrival_wait failures/time");
    for (n,c) in [(1,1),(2,1),(4,1),(4,2),(8,2)] {
        let (busy,wait,flow) = views(n,c,1.0,4.0).unwrap();
        println!("{n:10} {c:9} {busy:9.6} {wait:12.6} {flow:13.6}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64,b: f64) { assert!((a-b).abs()<1e-11,"{a} != {b}"); }

    #[test]
    fn labelled_subsets() {
        for n in 1..=8 {
            for c in 1..=n {
                for a in [0.25,1.0,2.0,4.0] {
                    for b in [0.125,0.5,1.0,4.0] {
                        let mut bins = vec![0.0;n+1];
                        for mask in 0..1usize<<n {
                            let k = mask.count_ones() as usize;
                            let fact = (1..=k).product::<usize>() as f64;
                            let cap = (1..=k).map(|j| j.min(c)).product::<usize>() as f64;
                            bins[k]+=fact*f64::powi(a/b,k as i32)/cap;
                        }
                        let normalizer: f64 = bins.iter().sum();
                        let p = stationary(n,c,a,b).unwrap();
                        for (x,y) in p.iter().zip(&bins) { close(*x,y/normalizer); }
                        let (busy,wait,flow) = views(n,c,a,b).unwrap();
                        close(flow,p.iter().enumerate().map(|(k,x)| b*k.min(c) as f64*x).sum());
                        close(busy,bins[c..].iter().sum::<f64>()/normalizer);
                        let denom: f64 = (0..=n).map(|k| (n-k) as f64*bins[k]).sum();
                        close(wait,(c..=n).map(|k| (n-k) as f64*bins[k]).sum::<f64>()/denom);
                    }
                }
            }
        }
    }

    #[test]
    fn edge_cases() {
        assert_eq!(views(1,1,1.0,1.0).unwrap(),(0.5,0.0,0.5));
        assert!(stationary(0,1,1.0,1.0).is_err());
        assert!(stationary(2,3,1.0,1.0).is_err());
        assert!(stationary(2,1,0.0,1.0).is_err());
        assert!(stationary(2,1,f64::NAN,1.0).is_err());
    }
}
