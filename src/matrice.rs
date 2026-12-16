use crate::calcul::{bin, evaluer, Env, Val, E, F, R};
use crate::exact::{c, complexe, Rat, X};
use crate::saisie::{lire, texte};

#[derive(Clone, Debug, PartialEq)]
pub struct Mat {
    pub c: usize,
    pub v: Vec<Val>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Res {
    Nb(Val),
    Mat(Mat),
}

pub enum Forme {
    N(E),
    M(Mat),
}
use Forme::{M, N};

impl Res {
    pub fn ecrire(&self, decimal: bool) -> (&'static str, String, Option<String>) {
        match self {
            Res::Nb(v) => v.ecrire(decimal),
            Res::Mat(m) => {
                let exacte = m.v.iter().all(|v| v.ecrire(decimal).0 == "=");
                let cases: String = m.v.iter().map(|v| format!("{{{}}}", if exacte { v.ecrire(decimal).1 } else { complexe(v.z, 6) })).collect();
                (if exacte { "=" } else { "≈" }, format!("\\m{}{}{cases}", m.l(), m.c), None)
            }
        }
    }

    pub fn copie(&self) -> String {
        let en_texte = |v: &Val| texte(&lire(&v.ecrire(false).1));
        match self {
            Res::Nb(v) => en_texte(v),
            Res::Mat(m) => m.v.chunks(m.c).map(|l| l.iter().map(en_texte).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n"),
        }
    }
}

pub fn zero() -> Val {
    Val::exact(X::int(0))
}

pub fn un() -> Val {
    Val::exact(X::int(1))
}

fn retrancher(a: &Val, k: &Val, b: &Val) -> Val {
    let kb = k.mul(b);
    let r = a.add(&kb.neg());
    if r.x.is_none() && r.z.abs() <= 1e-12 * a.z.abs().max(kb.z.abs()) { Val::approx(c(0.0, 0.0)) } else { r }
}

pub fn choisir_pivot(t: &[Vec<Val>], depuis: usize, col: usize) -> Option<usize> {
    let mut candidats = (depuis..t.len()).filter(|&i| !t[i][col].nul());
    if t.iter().flatten().all(|v| v.x.is_some()) {
        let unite = candidats.clone().find(|&i| t[i][col].z.im == 0.0 && t[i][col].z.re.abs() == 1.0);
        return unite.or_else(|| candidats.next());
    }
    candidats.max_by(|&i, &j| t[i][col].z.abs().total_cmp(&t[j][col].z.abs()))
}

pub fn eliminer(t: &mut [Vec<Val>], pivot: usize, cible: usize, col: usize) -> Val {
    if t[cible][col].nul() {
        return zero();
    }
    let k = t[cible][col].div(&t[pivot][col]);
    t[cible] = t[cible].iter().zip(&t[pivot]).map(|(a, b)| retrancher(a, &k, b)).collect();
    t[cible][col] = zero();
    k
}

pub fn reduire_lignes(t: &mut [Vec<Val>], colonnes: usize) -> (Vec<usize>, Val) {
    let (mut pivots, mut det) = (vec![], un());
    for col in 0..colonnes {
        let r = pivots.len();
        let Some(p) = choisir_pivot(t, r, col) else {
            det = zero();
            continue;
        };
        if p != r {
            t.swap(p, r);
            det = det.neg();
        }
        let tete = t[r][col].clone();
        det = det.mul(&tete);
        t[r] = t[r].iter().map(|v| v.div(&tete)).collect();
        for i in (0..t.len()).filter(|&i| i != r) {
            eliminer(t, r, i, col);
        }
        pivots.push(col);
    }
    (pivots, det)
}

impl Mat {
    pub fn l(&self) -> usize {
        self.v.len() / self.c
    }
    fn identite(n: usize) -> Mat {
        Mat { c: n, v: (0..n * n).map(|k| if k % (n + 1) == 0 { un() } else { zero() }).collect() }
    }
    fn lignes(&self) -> Vec<Vec<Val>> {
        self.v.chunks(self.c).map(<[Val]>::to_vec).collect()
    }
    fn par(&self, k: &Val) -> Mat {
        Mat { c: self.c, v: self.v.iter().map(|v| v.mul(k)).collect() }
    }
    fn taille(&self) -> String {
        format!("{} × {}", self.l(), self.c)
    }
    fn carree(&self, quoi: &str) -> R<()> {
        if self.l() == self.c { Ok(()) } else { Err(format!("{quoi} demande une matrice carrée, celle-ci est {}.", self.taille())) }
    }
    fn plus(&self, o: &Mat) -> R<Mat> {
        if (self.l(), self.c) != (o.l(), o.c) {
            return Err(format!("On n’additionne que des matrices de même taille : ici {} et {}.", self.taille(), o.taille()));
        }
        Ok(Mat { c: self.c, v: self.v.iter().zip(&o.v).map(|(a, b)| a.add(b)).collect() })
    }
    fn fois(&self, o: &Mat) -> R<Mat> {
        if self.c != o.l() {
            return Err(format!("Produit impossible : matrices {} et {}, il faut autant de colonnes à gauche que de lignes à droite.", self.taille(), o.taille()));
        }
        let case = |i: usize, j: usize| (0..self.c).fold(zero(), |s, k| s.add(&self.v[i * self.c + k].mul(&o.v[k * o.c + j])));
        Ok(Mat { c: o.c, v: (0..self.l() * o.c).map(|n| case(n / o.c, n % o.c)).collect() })
    }
    fn inverse(&self) -> R<Mat> {
        self.carree("L’inverse")?;
        let n = self.c;
        let mut t = self.lignes();
        for (l, i) in t.iter_mut().zip(Mat::identite(n).lignes()) {
            l.extend(i);
        }
        if reduire_lignes(&mut t, n).0.len() < n {
            return Err("Cette matrice n’est pas inversible : son déterminant est nul.".into());
        }
        Ok(Mat { c: n, v: t.into_iter().flat_map(|l| l.into_iter().skip(n)).collect() })
    }
    fn puissance(&self, n: i128) -> R<Mat> {
        self.carree("Une puissance")?;
        if n.unsigned_abs() > 1000 {
            return Err("Une puissance de matrice va jusqu’à 1000.".into());
        }
        let (mut r, mut b, mut k) = (Mat::identite(self.c), if n < 0 { self.inverse()? } else { self.clone() }, n.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                r = r.fois(&b)?;
            }
            k >>= 1;
            if k > 0 {
                b = b.fois(&b)?;
            }
        }
        Ok(r)
    }
}

pub fn contient(e: &E, refs: &[Res]) -> bool {
    match e {
        E::Mat(..) => true,
        E::Ref(n) => matches!(n.checked_sub(1).and_then(|k| refs.get(k)), Some(Res::Mat(_))),
        E::Neg(a) | E::F(_, a) | E::Fact(a) => contient(a, refs),
        E::Bin(_, a, b) => contient(a, refs) || contient(b, refs),
        E::Int(k) | E::Som(k) => k.iter().any(|e| contient(e, refs)),
        E::Der(k) => k.iter().any(|e| contient(e, refs)),
        _ => false,
    }
}

const NOMBRE: &str = "Cette opération demande un nombre, pas une matrice.";

pub fn reduire(e: &E, env: &mut Env) -> R<Forme> {
    if !contient(e, env.refs) {
        return Ok(N(e.clone()));
    }
    let valeur = |v: Val| E::V(Box::new(v));
    Ok(match e {
        E::Mat(c, cases) => {
            let v = cases
                .iter()
                .map(|k| match reduire(k, env)? {
                    N(e) => evaluer(&e, env),
                    M(_) => Err("Une matrice ne contient que des nombres.".into()),
                })
                .collect::<R<_>>()?;
            M(Mat { c: *c, v })
        }
        E::Ref(n) => match &env.refs[n - 1] {
            Res::Mat(m) => M(m.clone()),
            Res::Nb(_) => N(e.clone()),
        },
        E::Neg(a) => match reduire(a, env)? {
            N(a) => N(E::Neg(Box::new(a))),
            M(a) => M(a.par(&un().neg())),
        },
        E::Fact(a) => match reduire(a, env)? {
            N(a) => N(E::Fact(Box::new(a))),
            M(_) => return Err(NOMBRE.into()),
        },
        E::F(f, a) => match (f, reduire(a, env)?) {
            (F::Det, M(a)) => {
                a.carree("Le déterminant")?;
                N(valeur(reduire_lignes(&mut a.lignes(), a.c).1))
            }
            (F::Rang, M(a)) => N(E::Nb(Rat::int(reduire_lignes(&mut a.lignes(), a.c).0.len() as i128))),
            (F::Transp, M(a)) => M(Mat { c: a.l(), v: (0..a.v.len()).map(|n| a.v[(n % a.l()) * a.c + n / a.l()].clone()).collect() }),
            (_, N(a)) => N(E::F(*f, Box::new(a))),
            _ => return Err("Cette fonction demande un nombre, pas une matrice.".into()),
        },
        E::Bin(op, a, b) => match (op, reduire(a, env)?, reduire(b, env)?) {
            (_, N(a), N(b)) => N(bin(*op, a, b)),
            ('+', M(a), M(b)) => M(a.plus(&b)?),
            ('−', M(a), M(b)) => M(a.plus(&b.par(&un().neg()))?),
            ('×', M(a), M(b)) => M(a.fois(&b)?),
            ('×', M(m), N(k)) | ('×', N(k), M(m)) => M(m.par(&evaluer(&k, env)?)),
            ('÷', M(m), N(k)) => M(m.par(&evaluer(&bin('÷', valeur(un()), k), env)?)),
            ('÷', _, M(_)) => return Err("On ne divise pas par une matrice : multipliez par son inverse (puissance −1).".into()),
            ('^', M(m), N(n)) => {
                let n = evaluer(&n, env)?.x.and_then(|x| x.as_int()).ok_or("Une matrice ne s’élève qu’à une puissance entière.")?;
                M(m.puissance(n)?)
            }
            ('^', _, M(_)) => return Err(NOMBRE.into()),
            _ => return Err("On n’additionne pas un nombre et une matrice.".into()),
        },
        _ => return Err("Les matrices ne vont pas dans une intégrale, une somme ou une dérivée.".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calcul::calculer;

    fn res(t: &str) -> String {
        let refs = [calculer(&lire("\\m22{1}{2}{3}{4}"), false, &[]).unwrap_or_else(|e| panic!("{e}"))];
        match calculer(&lire(t), false, &refs) {
            Ok(v) => {
                let (s, t, _) = v.ecrire(false);
                format!("{s} {t}")
            }
            Err(e) => format!("! {e}"),
        }
    }

    #[test]
    fn matrices() {
        for (t, attendu) in [
            ("r1", "= \\m22{1}{2}{3}{4}"),
            ("r1\\p{−1}", "= \\m22{−2}{1}{\\f{3}{2}}{−\\f{1}{2}}"),
            ("r1r1\\p{−1}", "= \\m22{1}{0}{0}{1}"),
            ("r1\\p{2}", "= \\m22{7}{10}{15}{22}"),
            ("r1\\p{0}", "= \\m22{1}{0}{0}{1}"),
            ("2r1−r1÷2", "= \\m22{\\f{3}{2}}{3}{\\f{9}{2}}{6}"),
            ("det(r1)", "= −2"),
            ("\\r{2−det(r1)}+1", "= 3"),
            ("transp(\\m23{1}{2}{3}{4}{5}{6})", "= \\m32{1}{4}{2}{5}{3}{6}"),
            ("\\m23{1}{2}{3}{4}{5}{6}\\m31{1}{0}{−1}", "= \\m21{−2}{−2}"),
            ("rang(\\m33{1}{2}{3}{4}{5}{6}{7}{8}{9})", "= 2"),
            ("det(\\m33{1}{2}{3}{4}{5}{6}{7}{8}{9})", "= 0"),
            ("det(\\m33{0}{2}{1}{1}{0}{0}{0}{1}{3})", "= −5"),
            ("det(\\m22{\\r{2}}{1}{1}{\\r{2}})", "= 1"),
            ("det(\\m22{ln(2)}{ln(4)}{1}{2})", "= 0"),
            ("\\m22{ln(2)}{0}{0}{1}", "≈ \\m22{0,693147}{0}{0}{1}"),
            ("\\m22{1}{1}{0}{1}\\p{1000}", "= \\m22{1}{1000}{0}{1}"),
        ] {
            assert_eq!(res(t), attendu, "{t}");
        }
        for t in [
            "\\m22{1}{2}{2}{4}\\p{−1}", "r1+1", "1÷r1", "r1\\p{0,5}", "2\\p{r1}", "sin(r1)", "det(\\m23{1}{2}{3}{4}{5}{6})", "r1+\\m21{1}{2}", "\\m21{1}{2}r1", "det(3)",
            "\\m22{1}{}{3}{4}", "\\m21{r1}{2}", "\\s{1}{3}{det(r1)}", "r1÷0", "r1!", "r1+r7",
        ] {
            assert!(res(t).starts_with('!'), "{t} donne {}", res(t));
        }
    }
}
