use std::collections::BTreeMap;
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct C {
    pub re: f64,
    pub im: f64,
}

pub const fn c(re: f64, im: f64) -> C {
    C { re, im }
}

impl C {
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn fini(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
    pub fn rac(self) -> C {
        if self.im == 0.0 {
            return if self.re < 0.0 { c(0.0, (-self.re).sqrt()) } else { c(self.re.sqrt(), 0.0) };
        }
        let m = self.abs();
        c(((m + self.re) / 2.0).sqrt(), ((m - self.re) / 2.0).sqrt().copysign(self.im))
    }
    pub fn exp(self) -> C {
        let m = self.re.exp();
        if self.im == 0.0 { c(m, 0.0) } else { c(m * self.im.cos(), m * self.im.sin()) }
    }
    pub fn puissance(self, n: i64) -> C {
        if self.im == 0.0 {
            return c(self.re.powf(n as f64), 0.0);
        }
        let (mut r, mut b, mut k) = (c(1.0, 0.0), self, n.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                r = r * b;
            }
            b = b * b;
            k >>= 1;
        }
        if n < 0 { c(1.0, 0.0) / r } else { r }
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        c(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        c(self.re - o.re, self.im - o.im)
    }
}
impl Neg for C {
    type Output = C;
    fn neg(self) -> C {
        c(0.0 - self.re, 0.0 - self.im)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        if self.im == 0.0 && o.im == 0.0 {
            return c(self.re * o.re, 0.0);
        }
        c(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Div for C {
    type Output = C;
    fn div(self, o: C) -> C {
        if o.im == 0.0 {
            return c(self.re / o.re, self.im / o.re);
        }
        let m = o.re * o.re + o.im * o.im;
        c((self.re * o.re + self.im * o.im) / m, (self.im * o.re - self.re * o.im) / m)
    }
}

fn pgcd(a: u128, b: u128) -> u128 {
    if b == 0 { a } else { pgcd(b, a % b) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rat {
    pub n: i128,
    pub d: i128,
}

impl Rat {
    pub const fn int(n: i128) -> Rat {
        Rat { n, d: 1 }
    }
    pub fn new(n: i128, d: i128) -> Option<Rat> {
        if d == 0 || n == i128::MIN || d == i128::MIN {
            return None;
        }
        let g = pgcd(n.unsigned_abs(), d.unsigned_abs()) as i128 * d.signum();
        Some(Rat { n: n / g, d: d / g })
    }
    pub fn add(self, o: Rat) -> Option<Rat> {
        Rat::new(self.n.checked_mul(o.d)?.checked_add(o.n.checked_mul(self.d)?)?, self.d.checked_mul(o.d)?)
    }
    pub fn mul(self, o: Rat) -> Option<Rat> {
        let (a, b) = (Rat::new(self.n, o.d)?, Rat::new(o.n, self.d)?);
        Rat::new(a.n.checked_mul(b.n)?, a.d.checked_mul(b.d)?)
    }
    pub fn neg(self) -> Rat {
        Rat { n: -self.n, d: self.d }
    }
    pub fn inv(self) -> Option<Rat> {
        Rat::new(self.d, self.n)
    }
    pub fn f64(self) -> f64 {
        self.n as f64 / self.d as f64
    }
    pub fn decimal(self) -> Option<String> {
        let (mut d, mut k, mut n) = (self.d, 0usize, self.n);
        while d % 10 == 0 {
            (d, k) = (d / 10, k + 1);
        }
        for (p, q) in [(2, 5), (5, 2)] {
            while d % p == 0 {
                (d, k, n) = (d / p, k + 1, n.checked_mul(q)?);
            }
        }
        if d != 1 || k > 12 {
            return None;
        }
        let chiffres = format!("{:0>1$}", n.unsigned_abs(), k + 1);
        let (ent, dec) = chiffres.split_at(chiffres.len() - k);
        let signe = if n < 0 { "−" } else { "" };
        Some(if k == 0 { format!("{signe}{}", grouper(ent)) } else { format!("{signe}{},{dec}", grouper(ent)) })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Cle {
    i: bool,
    pi: i16,
    e: i16,
    rad: u64,
}
const UN: Cle = Cle { i: false, pi: 0, e: 0, rad: 1 };

#[derive(Clone, PartialEq, Debug, Default)]
pub struct X(BTreeMap<Cle, Rat>);

fn carre(n: u128) -> Option<(i128, u64)> {
    let (mut dehors, mut dedans, mut reste, mut p) = (1u128, 1u128, n, 2u128);
    while p * p <= reste && p <= 1_000_000 {
        while reste % (p * p) == 0 {
            reste /= p * p;
            dehors = dehors.checked_mul(p)?;
        }
        if reste % p == 0 {
            reste /= p;
            dedans *= p;
        }
        p += 1;
    }
    let r = (reste as f64).sqrt().round() as u128;
    if r > 1 && r.checked_mul(r) == Some(reste) {
        dehors = dehors.checked_mul(r)?;
        reste = 1;
    } else if reste > 1_000_000_000_000 {
        return None;
    }
    Some((dehors.try_into().ok()?, dedans.checked_mul(reste)?.try_into().ok()?))
}

impl X {
    fn terme(cle: Cle, q: Rat) -> X {
        let mut m = BTreeMap::new();
        if q.n != 0 {
            m.insert(cle, q);
        }
        X(m)
    }
    pub fn rat(q: Rat) -> X {
        X::terme(UN, q)
    }
    pub fn int(n: i128) -> X {
        X::rat(Rat::int(n))
    }
    pub fn pi() -> X {
        X::terme(Cle { pi: 1, ..UN }, Rat::int(1))
    }
    pub fn e(k: i16) -> X {
        X::terme(Cle { e: k, ..UN }, Rat::int(1))
    }
    pub fn i() -> X {
        X::terme(Cle { i: true, ..UN }, Rat::int(1))
    }
    pub fn nul(&self) -> bool {
        self.0.is_empty()
    }
    pub fn reel(&self) -> bool {
        self.0.keys().all(|k| !k.i)
    }
    pub fn partie(&self, imaginaire: bool) -> X {
        X(self.0.iter().filter(|(k, _)| k.i == imaginaire).map(|(k, q)| (Cle { i: false, ..*k }, *q)).collect())
    }
    pub fn conj(&self) -> X {
        X(self.0.iter().map(|(k, q)| (*k, if k.i { q.neg() } else { *q })).collect())
    }
    pub fn as_rat(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::int(0)),
            1 => self.0.get(&UN).copied(),
            _ => None,
        }
    }
    pub fn as_int(&self) -> Option<i128> {
        self.as_rat().filter(|q| q.d == 1).map(|q| q.n)
    }
    pub fn add(&self, o: &X) -> Option<X> {
        let mut m = self.0.clone();
        for (k, q) in &o.0 {
            let s = m.get(k).copied().unwrap_or(Rat::int(0)).add(*q)?;
            if s.n == 0 {
                m.remove(k);
            } else {
                m.insert(*k, s);
            }
        }
        Some(X(m))
    }
    pub fn neg(&self) -> X {
        X(self.0.iter().map(|(k, q)| (*k, q.neg())).collect())
    }
    pub fn sub(&self, o: &X) -> Option<X> {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &X) -> Option<X> {
        if self.0.len() * o.0.len() > 400 {
            return None;
        }
        let mut r = X::default();
        for (a, p) in &self.0 {
            for (b, q) in &o.0 {
                let g = pgcd(a.rad as u128, b.rad as u128) as u64;
                let mut v = p.mul(*q)?.mul(Rat::int(g as i128))?;
                if a.i && b.i {
                    v = v.neg();
                }
                let cle = Cle { i: a.i != b.i, pi: a.pi.checked_add(b.pi)?, e: a.e.checked_add(b.e)?, rad: (a.rad / g).checked_mul(b.rad / g)? };
                r = r.add(&X::terme(cle, v))?;
            }
        }
        Some(r)
    }
    pub fn inv(&self) -> Option<X> {
        let (mut num, mut den) = (X::int(1), self.clone());
        for _ in 0..8 {
            if den.0.len() == 1 {
                let (k, q) = den.0.first_key_value()?;
                let v = q.mul(Rat::int(k.rad as i128))?.inv()?;
                let t = X::terme(Cle { i: k.i, pi: -k.pi, e: -k.e, rad: k.rad }, if k.i { v.neg() } else { v });
                return num.mul(&t);
            }
            let conj = if !den.reel() {
                den.conj()
            } else {
                let rad = den.0.keys().map(|k| k.rad).find(|&r| r > 1)?;
                let p = (2..=rad).take(1_000_000).find(|p| rad % p == 0)?;
                X(den.0.iter().map(|(k, q)| (*k, if k.rad % p == 0 { q.neg() } else { *q })).collect())
            };
            num = num.mul(&conj)?;
            den = den.mul(&conj)?;
        }
        None
    }
    pub fn div(&self, o: &X) -> Option<X> {
        self.mul(&o.inv()?)
    }
    pub fn puissance(&self, n: i128) -> Option<X> {
        if n.unsigned_abs() > 4096 {
            return None;
        }
        let (mut r, mut b, mut k) = (X::int(1), if n < 0 { self.inv()? } else { self.clone() }, n.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                r = r.mul(&b)?;
            }
            k >>= 1;
            if k > 0 {
                b = b.mul(&b)?;
            }
        }
        Some(r)
    }
    pub fn rac(&self) -> Option<X> {
        if self.nul() {
            return Some(X::default());
        }
        if self.0.len() > 1 {
            return None;
        }
        let (k, q) = self.0.first_key_value()?;
        if k.i || k.rad != 1 || k.pi % 2 != 0 || k.e % 2 != 0 {
            return None;
        }
        let (dehors, dedans) = carre(q.n.unsigned_abs().checked_mul(q.d as u128)?)?;
        Some(X::terme(Cle { i: q.n < 0, pi: k.pi / 2, e: k.e / 2, rad: dedans }, Rat::new(dehors, q.d)?))
    }
    pub fn multiple_de_pi(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::int(0)),
            1 => self.0.get(&Cle { pi: 1, ..UN }).copied(),
            _ => None,
        }
    }
    pub fn exposant_de_e(&self) -> Option<i16> {
        let (k, q) = self.0.first_key_value()?;
        (self.0.len() == 1 && *q == Rat::int(1) && Cle { e: 0, ..*k } == UN).then_some(k.e)
    }
    pub fn num(&self) -> C {
        self.0.iter().fold(c(0.0, 0.0), |s, (k, q)| {
            let v = q.f64() * (k.rad as f64).sqrt() * std::f64::consts::PI.powi(k.pi as i32) * (k.e as f64).exp();
            s + if k.i { c(0.0, v) } else { c(v, 0.0) }
        })
    }

    pub fn lisible(&self) -> bool {
        self.0.len() <= 4 && self.0.values().all(|q| q.d <= 1_000_000 && (q.d == 1 || q.n.abs() <= 1_000_000_000))
    }

    pub fn ecrire(&self) -> String {
        if self.nul() {
            return "0".into();
        }
        let simple = |k: &Cle| Cle { i: false, ..*k } == UN;
        if self.0.len() > 1 && self.0.keys().any(|k| k.i) && self.0.keys().all(simple) {
            let im = X(self.0.iter().filter(|(k, _)| k.i).map(|(k, q)| (*k, *q)).collect());
            let re = self.partie(false).ecrire();
            let t = im.ecrire();
            return match t.strip_prefix('−') {
                Some(t) => format!("{re} − {t}"),
                None => format!("{re} + {t}"),
            };
        }
        let (pi, e) = self.0.keys().fold((0, 0), |(p, e), k| (p.min(k.pi), e.min(k.e)));
        let den = self.0.values().fold(1i128, |m, q| (m / pgcd(m as u128, q.d as u128) as i128).saturating_mul(q.d));
        let mut s = String::new();
        for (j, (k, q)) in self.0.iter().enumerate() {
            let n = q.n.saturating_mul(den / q.d);
            s += match (j, n < 0) {
                (0, true) => "−",
                (0, false) => "",
                (_, true) => " − ",
                _ => " + ",
            };
            let mut t = String::new();
            for (b, p) in [("π", k.pi - pi), ("e", k.e - e)] {
                t += &match p {
                    0 => String::new(),
                    1 => b.into(),
                    _ => format!("{b}\\p{{{p}}}"),
                };
            }
            if k.i {
                t += "i";
            }
            if k.rad > 1 {
                t += &format!("\\r{{{}}}", grouper(&k.rad.to_string()));
            }
            if n.abs() != 1 || t.is_empty() {
                s += &grouper(&n.unsigned_abs().to_string());
            }
            s += &t;
        }
        let mut bas = String::new();
        if den > 1 {
            bas += &grouper(&den.to_string());
        }
        for (b, p) in [("π", -pi), ("e", -e)] {
            bas += &match p {
                0 => String::new(),
                1 => b.into(),
                _ => format!("{b}\\p{{{p}}}"),
            };
        }
        if bas.is_empty() {
            return s;
        }
        match s.strip_prefix('−') {
            Some(t) if self.0.len() == 1 => format!("−\\f{{{t}}}{{{bas}}}"),
            _ => format!("\\f{{{s}}}{{{bas}}}"),
        }
    }
}

pub fn grouper(chiffres: &str) -> String {
    if chiffres.len() < 5 {
        return chiffres.into();
    }
    let mut s = String::new();
    for (i, ch) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i) % 3 == 0 {
            s.push('\u{202f}');
        }
        s.push(ch);
    }
    s
}

pub fn nombre(v: f64, chiffres: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let sci = format!("{:.*e}", chiffres - 1, v.abs());
    let (m, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let signe = if v < 0.0 { "−" } else { "" };
    let propre = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    if !(-5..15).contains(&exp) {
        let exp = exp.to_string().replace('-', "−");
        return format!("{signe}{} × 10\\p{{{exp}}}", propre(m).replace('.', ","));
    }
    let arrondi: f64 = sci.parse().unwrap_or(v);
    let s = propre(&format!("{:.*}", (chiffres as i32 - 1 - exp).max(0) as usize, arrondi));
    let (ent, dec) = s.split_once('.').unwrap_or((&s, ""));
    format!("{signe}{}{}{dec}", grouper(ent), if dec.is_empty() { "" } else { "," })
}

pub fn complexe(z: C, chiffres: usize) -> String {
    if z.im == 0.0 {
        return nombre(z.re, chiffres);
    }
    let im = nombre(z.im.abs(), chiffres);
    let im = if im == "1" { "i".into() } else { format!("{im}i") };
    if z.re == 0.0 {
        return format!("{}{im}", if z.im < 0.0 { "−" } else { "" });
    }
    format!("{} {} {im}", nombre(z.re, chiffres), if z.im < 0.0 { "−" } else { "+" })
}
