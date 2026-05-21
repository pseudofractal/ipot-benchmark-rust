extern crate openblas_src;

use ndarray::{Array1, Array2, ShapeBuilder, azip, par_azip};
use num_complex::Complex64;
use rand_distr::{Distribution, StandardNormal};

pub fn run_ipot(n_samples: usize) -> f64 {
  let n_qubits = 6;
  let n_states = 1 << n_qubits;

  let beta = 0.05;
  let max_iter = 500_usize;
  let l = 3_usize;

  let ensemble1 = gen_dist(n_samples, n_states);
  let ensemble2 = gen_dist(n_samples, n_states);
  let raw_overlap = ensemble1.t().dot(&ensemble2);

  let mut c = Array2::<f64>::zeros((n_samples, n_samples).f());

  par_azip!((c_val in &mut c, &z in &raw_overlap) {
      *c_val = 1.0 - z.norm_sqr();
  });

  let a1 = Array1::from_elem(n_samples, 1.0 / n_samples as f64);
  let a2 = Array1::from_elem(n_samples, 1.0 / n_samples as f64);

  let p = ipot_wd(&a1, &a2, &c, beta, max_iter, l);

  (&p * &c).sum()
}

fn gen_dist(n_samples: usize, n_states: usize) -> Array2<Complex64> {
  let mut rng = rand::rng();
  let mut matrix = Array2::<Complex64>::zeros((n_states, n_samples).f());

  for mut col in matrix.columns_mut() {
    let mut norm_sqr = 0.0;
    for el in col.iter_mut() {
      let re: f64 = StandardNormal.sample(&mut rng);
      let im: f64 = StandardNormal.sample(&mut rng);
      *el = Complex64::new(re, im);
      norm_sqr += re * re + im * im;
    }
    let inv_norm = 1.0 / norm_sqr.sqrt();
    col.mapv_inplace(|x| x * inv_norm);
  }
  matrix
}

fn ipot_wd(
  a1: &Array1<f64>,
  a2: &Array1<f64>,
  c: &Array2<f64>,
  beta: f64,
  max_iter: usize,
  l: usize,
) -> Array2<f64> {
  let n = a1.len();

  let mut p = Array2::<f64>::from_elem((n, n).f(), 1.0 / (n as f64).powi(2));
  let mut q = Array2::<f64>::zeros((n, n).f());
  let mut u = Array1::<f64>::ones(n);
  let mut v = Array1::<f64>::ones(n);

  let mut q_dot_v = Array1::<f64>::zeros(n);
  let mut qt_dot_u = Array1::<f64>::zeros(n);

  let k = c.mapv(|val| (-val / beta).exp());

  for _ in 0..max_iter {
    par_azip!((el_q in &mut q, &el_k in &k, &el_p in &p) *el_q = el_k * el_p);

    for _ in 0..l {
      q_dot_v.assign(&q.dot(&v));
      par_azip!((el_u in &mut u, &el_a1 in a1, &el_qv in &q_dot_v) *el_u = el_a1 / el_qv );

      qt_dot_u.assign(&q.t().dot(&u));
      par_azip!((el_v in &mut v, &el_a2 in a2, &el_qtu in &qt_dot_u) *el_v = el_a2 / el_qtu );
    }

    q.columns_mut()
      .into_iter()
      .zip(p.columns_mut())
      .zip(v.iter())
      .for_each(|((q_col, mut p_col), &v_j)| {
        azip!((p_val in &mut p_col, &q_val in &q_col, &u_i in &u) {
            *p_val = u_i * q_val * v_j;
        });
      });
  }
  p
}
