use crate::exact::{c, complexe, nombre, Rat, C, X};
use crate::matrice::{reduire, Forme, Res};
use crate::saisie::{nom_en, Item, Row, Sorte};
use std::f64::consts::PI;

pub type R<T> = Result<T, String>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum F {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Ln,
    Log,
    Exp,
    Rac,
    Abs,
    Arg,
    Conj,
    Re,
    Im,
    Det,
    Transp,
    Rang,
}

#[derive(Clone, PartialEq, Debug)]
pub enum E {
    Nb(Rat),
    Pi,
    Eu,
    I,
    Var(char),
    Ref(usize),
    Neg(Box<E>),
    Bin(char, Box<E>, Box<E>),
    F(F, Box<E>),
    Fact(Box<E>),
    Int(Box<[E; 3]>),
    Som(Box<[E; 3]>),
    Der(Box<[E; 2]>),
    Mat(usize, Vec<E>),
    V(Box<Val>),
}

pub fn bin(op: char, a: E, b: E) -> E {
    E::Bin(op, Box::new(a), Box::new(b))
}
fn fonc(f: F, a: E) -> E {
    E::F(f, Box::new(a))
}
fn nb(n: i128) -> E {
    E::Nb(Rat::int(n))
}

struct Lecteur<'a> {
    r: &'a [Item],
    p: usize,
    niveau: usize,
}

const NIVEAU_MAX: usize = 40;

pub fn analyser(r: &[Item]) -> R<E> {
    sous(r, 0)
}

fn sous(r: &[Item], niveau: usize) -> R<E> {
    if r.is_empty() {
        return Err("Il reste une case vide à remplir.".into());
    }
    let mut l = Lecteur { r, p: 0, niveau };
    let e = l.somme()?;
    match l.car() {
        None => Ok(e),
        Some(')') => Err("Une parenthèse fermée n’a jamais été ouverte.".into()),
        Some('=') => Err("Pour résoudre une équation, passez dans l’onglet Équation.".into()),
        Some(ch) => Err(format!("« {ch} » n’est pas à sa place.")),
    }
}

impl Lecteur<'_> {
    fn car(&self) -> Option<char> {
        match self.r.get(self.p) {
            Some(Item::C(ch)) => Some(*ch),
            Some(_) => Some('□'),
            None => None,
        }
    }

    fn somme(&mut self) -> R<E> {
        let mut g = self.produit()?;
        while let Some(op @ ('+' | '−')) = self.car() {
            self.p += 1;
            g = bin(op, g, self.produit()?);
        }
        Ok(g)
    }

    fn produit(&mut self) -> R<E> {
        let mut g = self.signe()?;
        loop {
            match self.car() {
                Some(op @ ('×' | '÷')) => {
                    self.p += 1;
                    g = bin(op, g, self.signe()?);
                }
                Some(ch) if self.commence(ch) => g = bin('×', g, self.facteur()?),
                _ => return Ok(g),
            }
        }
    }

    fn commence(&self, ch: char) -> bool {
        ch.is_alphanumeric() || "(π√,".contains(ch) || (ch == '□' && !matches!(self.r[self.p], Item::B(Sorte::Exp | Sorte::Ind, _)))
    }

    fn signe(&mut self) -> R<E> {
        let mut neg = false;
        while let Some(op @ ('+' | '−')) = self.car() {
            neg ^= op == '−';
            self.p += 1;
        }
        let e = self.facteur()?;
        Ok(if neg { E::Neg(Box::new(e)) } else { e })
    }

    fn facteur(&mut self) -> R<E> {
        self.niveau += 1;
        if self.niveau > NIVEAU_MAX {
            return Err("Cette formule a trop de niveaux imbriqués.".into());
        }
        let mut b = self.base()?;
        self.niveau -= 1;
        loop {
            match self.r.get(self.p) {
                Some(Item::C('!')) => b = E::Fact(Box::new(b)),
                Some(Item::B(Sorte::Exp, k)) => b = bin('^', b, sous(&k[0], self.niveau + 1)?),
                _ => return Ok(b),
            }
            self.p += 1;
        }
    }

    fn entre_parentheses(&mut self) -> R<E> {
        self.p += 1;
        if matches!(self.car(), None | Some(')')) {
            return Err("Il reste une parenthèse vide à remplir.".into());
        }
        let e = self.somme()?;
        match self.car() {
            Some(')') => self.p += 1,
            None => {}
            Some(ch) => return Err(format!("« {ch} » n’est pas à sa place.")),
        }
        Ok(e)
    }

    fn base(&mut self) -> R<E> {
        let Some(ch) = self.car() else { return Err("Il manque un nombre à la fin.".into()) };
        if ch.is_ascii_digit() || ch == ',' {
            return self.nombre();
        }
        if ch == '(' {
            return self.entre_parentheses();
        }
        if let Item::B(s, k) = &self.r[self.p] {
            self.p += 1;
            let n = self.niveau + 1;
            return match s {
                Sorte::Frac => Ok(bin('÷', sous(&k[0], n)?, sous(&k[1], n)?)),
                Sorte::Rac => Ok(fonc(F::Rac, sous(&k[0], n)?)),
                Sorte::Int => Ok(E::Int(Box::new([sous(&k[0], n)?, sous(&k[1], n)?, sous(&k[2], n)?]))),
                Sorte::Som => Ok(E::Som(Box::new([sous(&k[0], n)?, sous(&k[1], n)?, sous(&k[2], n)?]))),
                Sorte::Der => Ok(E::Der(Box::new([sous(&k[0], n)?, sous(&k[1], n)?]))),
                Sorte::Mat(_, c) => Ok(E::Mat(*c, k.iter().map(|k| sous(k, n)).collect::<R<_>>()?)),
                Sorte::Sys(_) | Sorte::Bar => Err("Cet élément ne se calcule pas.".into()),
                Sorte::Exp | Sorte::Ind => Err("Il manque ce qu’il faut élever à la puissance.".into()),
            };
        }
        if let Some(nom) = nom_en(self.r, self.p) {
            self.p += nom.chars().count();
            if nom == "r" {
                let mut t = String::new();
                while let Some(k @ '0'..='9') = self.car() {
                    t.push(k);
                    self.p += 1;
                }
                return t.parse().map(E::Ref).map_err(|_| format!("Il n’y a pas de ligne r{t}."));
            }
            return self.appel(nom);
        }
        self.p += 1;
        match ch {
            'π' => Ok(E::Pi),
            'e' => Ok(E::Eu),
            'i' => Ok(E::I),
            'a'..='z' | 'A'..='Z' => Ok(E::Var(ch)),
            _ => Err(format!("« {ch} » n’est pas à sa place.")),
        }
    }

    fn appel(&mut self, nom: &str) -> R<E> {
        let f = match nom {
            "arcsin" => F::Asin,
            "arccos" => F::Acos,
            "arctan" => F::Atan,
            "sin" => F::Sin,
            "cos" => F::Cos,
            "tan" => F::Tan,
            "ln" => F::Ln,
            "log" => F::Log,
            "exp" => F::Exp,
            "abs" => F::Abs,
            "arg" => F::Arg,
            "conj" => F::Conj,
            "Re" => F::Re,
            "Im" => F::Im,
            "det" => F::Det,
            "transp" => F::Transp,
            "rang" => F::Rang,
            _ => F::Rac,
        };
        let mut puissance = None;
        if let Some(Item::B(Sorte::Exp, k)) = self.r.get(self.p) {
            let p = sous(&k[0], self.niveau + 1)?;
            if matches!(p, E::Neg(_)) {
                return Err(format!("Pour la fonction réciproque, écrivez arc{nom}."));
            }
            puissance = Some(p);
            self.p += 1;
        }
        let arg = match self.car() {
            Some('(') => self.entre_parentheses()?,
            Some(ch) if self.commence(ch) => {
                let mut g = self.facteur()?;
                while self.car().is_some_and(|ch| ch != '(' && self.commence(ch)) && nom_en(self.r, self.p).is_none() {
                    g = bin('×', g, self.facteur()?);
                }
                g
            }
            _ => return Err(format!("Il manque la valeur après {nom}.")),
        };
        let e = fonc(f, arg);
        Ok(match puissance {
            Some(p) => bin('^', e, p),
            None => e,
        })
    }

    fn nombre(&mut self) -> R<E> {
        let trop = || "Ce nombre a trop de chiffres.".to_string();
        let (mut n, mut d, mut virgule, mut vu) = (0i128, 1i128, false, false);
        while let Some(ch) = self.car() {
            match ch.to_digit(10) {
                Some(k) => {
                    n = n.checked_mul(10).and_then(|n| n.checked_add(k as i128)).ok_or_else(trop)?;
                    if virgule {
                        d = d.checked_mul(10).ok_or_else(trop)?;
                    }
                    vu = true;
                }
                None if ch == ',' && !virgule => virgule = true,
                None if ch == ',' => return Err("Ce nombre a deux virgules.".into()),
                None => break,
            }
            self.p += 1;
        }
        if !vu {
            return Err("Il manque des chiffres autour de la virgule.".into());
        }
        Rat::new(n, d).map(E::Nb).ok_or_else(trop)
    }
}

impl E {
    pub fn libres(&self, v: &mut Vec<char>) {
        let sans = |corps: &E, lie: char, v: &mut Vec<char>| {
            let mut w = vec![];
            corps.libres(&mut w);
            v.extend(w.into_iter().filter(|x| *x != lie));
        };
        match self {
            E::Var(x) => v.push(*x),
            E::Neg(a) | E::F(_, a) | E::Fact(a) => a.libres(v),
            E::Bin(_, a, b) => {
                a.libres(v);
                b.libres(v);
            }
            E::Int(k) | E::Som(k) => {
                k[0].libres(v);
                k[1].libres(v);
                sans(&k[2], if matches!(self, E::Int(_)) { 'x' } else { 'n' }, v);
            }
            E::Der(k) => {
                k[1].libres(v);
                sans(&k[0], 'x', v);
            }
            E::Mat(_, k) => k.iter().for_each(|e| e.libres(v)),
            _ => {}
        }
    }

    pub fn depend(&self, x: char) -> bool {
        let mut v = vec![];
        self.libres(&mut v);
        v.contains(&x)
    }

    pub fn remplacer(&self, y: char, par: &E) -> E {
        let r = |e: &E| Box::new(e.remplacer(y, par));
        match self {
            E::Var(v) if *v == y => par.clone(),
            E::Neg(a) => E::Neg(r(a)),
            E::F(f, a) => E::F(*f, r(a)),
            E::Fact(a) => E::Fact(r(a)),
            E::Bin(op, a, b) => E::Bin(*op, r(a), r(b)),
            _ => self.clone(),
        }
    }

    pub fn lourde(&self) -> bool {
        match self {
            E::Int(_) | E::Som(_) | E::Der(_) => true,
            E::Neg(a) | E::F(_, a) | E::Fact(a) => a.lourde(),
            E::Bin(_, a, b) => a.lourde() || b.lourde(),
            _ => false,
        }
    }

    fn deriver(&self, x: char, deg: bool) -> Option<E> {
        if !self.depend(x) {
            return Some(nb(0));
        }
        let d = |e: &E| e.deriver(x, deg);
        let angle = |e: E| if deg { bin('×', e, bin('÷', E::Pi, nb(180))) } else { e };
        Some(match self {
            E::Var(_) => nb(1),
            E::Neg(a) => E::Neg(Box::new(d(a)?)),
            E::Bin(op @ ('+' | '−'), a, b) => bin(*op, d(a)?, d(b)?),
            E::Bin('×', a, b) => bin('+', bin('×', d(a)?, (**b).clone()), bin('×', (**a).clone(), d(b)?)),
            E::Bin('÷', a, b) if !b.depend(x) => bin('÷', d(a)?, (**b).clone()),
            E::Bin('÷', a, b) => {
                let haut = bin('−', bin('×', d(a)?, (**b).clone()), bin('×', (**a).clone(), d(b)?));
                bin('÷', haut, bin('^', (**b).clone(), nb(2)))
            }
            E::Bin(_, a, b) if !b.depend(x) => {
                let reste = bin('^', (**a).clone(), bin('−', (**b).clone(), nb(1)));
                bin('×', bin('×', (**b).clone(), reste), d(a)?)
            }
            E::Bin(_, a, b) if **a == E::Eu => bin('×', self.clone(), d(b)?),
            E::Bin(_, a, b) => {
                let g = bin('×', d(b)?, fonc(F::Ln, (**a).clone()));
                let h = bin('÷', bin('×', (**b).clone(), d(a)?), (**a).clone());
                bin('×', self.clone(), bin('+', g, h))
            }
            E::F(f, a) => {
                let u = || (**a).clone();
                let un_moins = || fonc(F::Rac, bin('−', nb(1), bin('^', u(), nb(2))));
                let inverse_angle = |e: E| if deg { bin('×', e, bin('÷', nb(180), E::Pi)) } else { e };
                let g = match f {
                    F::Sin => angle(fonc(F::Cos, u())),
                    F::Cos => angle(E::Neg(Box::new(fonc(F::Sin, u())))),
                    F::Tan => angle(bin('÷', nb(1), bin('^', fonc(F::Cos, u()), nb(2)))),
                    F::Asin => inverse_angle(bin('÷', nb(1), un_moins())),
                    F::Acos => inverse_angle(bin('÷', nb(-1), un_moins())),
                    F::Atan => inverse_angle(bin('÷', nb(1), bin('+', nb(1), bin('^', u(), nb(2))))),
                    F::Ln => bin('÷', nb(1), u()),
                    F::Log => bin('÷', nb(1), bin('×', u(), fonc(F::Ln, nb(10)))),
                    F::Exp => self.clone(),
                    F::Rac => bin('÷', nb(1), bin('×', nb(2), self.clone())),
                    F::Abs => bin('÷', u(), self.clone()),
                    _ => return None,
                };
                bin('×', g, d(a)?)
            }
            E::Som(k) if !k[0].depend(x) && !k[1].depend(x) && x != 'n' => E::Som(Box::new([k[0].clone(), k[1].clone(), d(&k[2])?])),
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Val {
    pub x: Option<X>,
    pub z: C,
}

impl Val {
    pub fn exact(x: X) -> Val {
        Val { z: x.num(), x: Some(x) }
    }
    pub fn approx(z: C) -> Val {
        Val { x: None, z }
    }
    pub fn nul(&self) -> bool {
        match &self.x {
            Some(x) => x.nul(),
            None => self.z == c(0.0, 0.0),
        }
    }
    fn combiner(&self, o: &Val, f: impl Fn(&X, &X) -> Option<X>, g: impl Fn(C, C) -> C) -> Val {
        match (&self.x, &o.x) {
            (Some(a), Some(b)) => f(a, b).map_or_else(|| Val::approx(g(self.z, o.z)), Val::exact),
            _ => Val::approx(g(self.z, o.z)),
        }
    }
    pub fn add(&self, o: &Val) -> Val {
        self.combiner(o, X::add, |a, b| a + b)
    }
    pub fn mul(&self, o: &Val) -> Val {
        self.combiner(o, X::mul, |a, b| a * b)
    }
    pub fn div(&self, o: &Val) -> Val {
        self.combiner(o, X::div, |a, b| a / b)
    }
    pub fn neg(&self) -> Val {
        Val { x: self.x.as_ref().map(X::neg), z: -self.z }
    }
    pub fn rac(&self) -> Val {
        self.x.as_ref().and_then(X::rac).map_or_else(|| Val::approx(self.z.rac()), Val::exact)
    }

    pub fn ecrire(&self, decimal: bool) -> (&'static str, String, Option<String>) {
        let Some(x) = self.x.as_ref().filter(|x| x.lisible()) else {
            return ("≈", complexe(self.z, 10), None);
        };
        if let Some(q) = x.as_rat() {
            if q.d == 1 {
                return ("=", x.ecrire(), None);
            }
            return match q.decimal() {
                Some(d) if decimal => ("=", d, None),
                Some(d) => ("=", x.ecrire(), Some(format!("= {d}"))),
                None => ("=", x.ecrire(), Some(format!("≈ {}", nombre(self.z.re, 7)))),
            };
        }
        let entiers = [false, true].iter().all(|i| x.partie(*i).as_int().is_some());
        ("=", x.ecrire(), (!entiers).then(|| format!("≈ {}", complexe(self.z, 7))))
    }
}

pub struct Env<'a> {
    pub deg: bool,
    pub refs: &'a [Res],
    pub vars: Vec<(char, C)>,
    pub vx: Vec<(char, X)>,
    pub budget: u64,
}

pub const BUDGET: u64 = 4_000_000;

impl<'a> Env<'a> {
    pub fn new(deg: bool, refs: &'a [Res]) -> Self {
        Env { deg, refs, vars: vec![], vx: vec![], budget: BUDGET }
    }
    fn payer(&mut self) -> R<()> {
        self.budget = self.budget.checked_sub(1).ok_or("Ce calcul est trop long.")?;
        Ok(())
    }
    fn reference(&self, n: usize) -> R<&Val> {
        match n.checked_sub(1).and_then(|k| self.refs.get(k)) {
            Some(Res::Nb(v)) => Ok(v),
            Some(Res::Mat(_)) => Err(format!("r{n} est une matrice : ici il faut un nombre.")),
            None => Err(format!("Il n’y a pas encore de ligne r{n}.")),
        }
    }
}

fn inconnue(x: char) -> String {
    format!("{x} n’a pas de valeur ici. Pour trouver {x}, passez dans l’onglet Équation.")
}

fn reel(z: C) -> R<f64> {
    if z.im == 0.0 {
        Ok(z.re)
    } else {
        Err("Cette fonction demande un nombre réel.".into())
    }
}

pub const DIV0: &str = "Division par zéro : ce calcul n’a pas de résultat.";

pub fn num(e: &E, env: &mut Env) -> R<C> {
    env.payer()?;
    Ok(match e {
        E::Nb(q) => c(q.f64(), 0.0),
        E::Pi => c(PI, 0.0),
        E::Eu => c(std::f64::consts::E, 0.0),
        E::I => c(0.0, 1.0),
        E::Var(x) => env.vars.iter().rev().find(|v| v.0 == *x).map(|v| v.1).ok_or_else(|| inconnue(*x))?,
        E::Ref(n) => env.reference(*n)?.z,
        E::V(v) => v.z,
        E::Mat(..) => return Err("Ici il faut un nombre, pas une matrice.".into()),
        E::Neg(a) => -num(a, env)?,
        E::Bin('^', a, b) => {
            let (z, b) = (num(a, env)?, num(b, env)?);
            if **a == E::Eu {
                return Ok(b.exp());
            }
            puissance(z, reel(b).map_err(|_| "Un exposant complexe n’est possible que sur e.".to_string())?)?
        }
        E::Bin(op, a, b) => {
            let (a, b) = (num(a, env)?, num(b, env)?);
            match op {
                '+' => a + b,
                '−' => a - b,
                '×' => a * b,
                _ if b == c(0.0, 0.0) => return Err(DIV0.into()),
                _ => a / b,
            }
        }
        E::Fact(a) => {
            let v = reel(num(a, env)?)?;
            if v < 0.0 || v.fract() != 0.0 {
                return Err("La factorielle demande un entier positif.".into());
            }
            if v > 170.0 {
                return Err("Ce résultat est trop grand pour être calculé.".into());
            }
            c((1..=v as u32).fold(1.0, |p, k| p * k as f64), 0.0)
        }
        E::F(f, a) => {
            let z = num(a, env)?;
            fonction(*f, z, env.deg)?
        }
        E::Int(k) => {
            let (a, b) = (reel(num(&k[0], env)?)?, reel(num(&k[1], env)?)?);
            integrer(&k[2], a, b, env)?
        }
        E::Som(k) => {
            let (a, b) = (reel(num(&k[0], env)?)?, reel(num(&k[1], env)?)?);
            if a.fract() != 0.0 || b.fract() != 0.0 || a.abs() > 9e15 || b.abs() > 9e15 {
                return Err("Les bornes d’une somme doivent être des entiers.".into());
            }
            let mut s = c(0.0, 0.0);
            let mut n = a;
            while n <= b {
                env.vars.push(('n', c(n, 0.0)));
                let t = num(&k[2], env);
                env.vars.pop();
                s = s + t?;
                n += 1.0;
            }
            s
        }
        E::Der(k) => {
            let d = derivee(&k[0], env.deg)?;
            let a = num(&k[1], env)?;
            env.vars.push(('x', a));
            let r = num(&k[0], env).and_then(|_| num(&d, env));
            env.vars.pop();
            r?
        }
    })
}

fn derivee(e: &E, deg: bool) -> R<E> {
    e.deriver('x', deg).ok_or_else(|| "Cette fonction n’a pas de dérivée calculable ici.".into())
}

fn puissance(a: C, b: f64) -> R<C> {
    if a == c(0.0, 0.0) && b < 0.0 {
        return Err(DIV0.into());
    }
    if b.fract() == 0.0 && b.abs() < 1e15 {
        return Ok(a.puissance(b as i64));
    }
    if a.im != 0.0 || a.re < 0.0 {
        return Err("Une puissance non entière demande un nombre positif.".into());
    }
    Ok(c(a.re.powf(b), 0.0))
}

const MATRICE: &str = "det, transp et rang demandent une matrice.";

fn fonction(f: F, z: C, deg: bool) -> R<C> {
    let vers = |t: f64| if deg { t.to_radians() } else { t };
    let depuis = |t: f64| if deg { t.to_degrees() } else { t };
    let r = |v: f64| c(v, 0.0);
    Ok(match f {
        F::Exp => z.exp(),
        F::Rac => z.rac(),
        F::Abs => r(z.abs()),
        F::Conj => c(z.re, 0.0 - z.im),
        F::Re => r(z.re),
        F::Im => r(z.im),
        F::Det | F::Transp | F::Rang => return Err(MATRICE.into()),
        F::Arg if z == c(0.0, 0.0) => return Err("0 n’a pas d’argument.".into()),
        F::Arg => r(depuis(z.im.atan2(z.re))),
        F::Sin => r(vers(reel(z)?).sin()),
        F::Cos => r(vers(reel(z)?).cos()),
        F::Tan => r(vers(reel(z)?).tan()),
        F::Atan => r(depuis(reel(z)?.atan())),
        F::Asin | F::Acos => {
            let v = reel(z)?;
            if v.abs() > 1.0 {
                return Err("arcsin et arccos demandent un nombre entre −1 et 1.".into());
            }
            r(depuis(if f == F::Asin { v.asin() } else { v.acos() }))
        }
        F::Ln | F::Log => {
            let v = reel(z)?;
            if v <= 0.0 {
                return Err("Le logarithme demande un nombre strictement positif.".into());
            }
            r(if f == F::Ln { v.ln() } else { v.log10() })
        }
    })
}

const GK: [(f64, f64, f64); 8] = [
    (0.991_455_371_120_812_6, 0.022_935_322_010_529_224, 0.0),
    (0.949_107_912_342_758_5, 0.063_092_092_629_978_55, 0.129_484_966_168_869_7),
    (0.864_864_423_359_769_1, 0.104_790_010_322_250_18, 0.0),
    (0.741_531_185_599_394_4, 0.140_653_259_715_525_92, 0.279_705_391_489_276_64),
    (0.586_087_235_467_691_1, 0.169_004_726_639_267_9, 0.0),
    (0.405_845_151_377_397_2, 0.190_350_578_064_785_4, 0.381_830_050_505_118_93),
    (0.207_784_955_007_898_47, 0.204_432_940_075_298_9, 0.0),
    (0.0, 0.209_482_141_084_727_82, 0.417_959_183_673_469_4),
];

fn integrer(f: &E, a: f64, b: f64, env: &mut Env) -> R<C> {
    let morceau = |a: f64, b: f64, env: &mut Env| -> R<(f64, f64, f64, C)> {
        let (m, h) = ((a + b) / 2.0, (b - a) / 2.0);
        let (mut k, mut g) = (c(0.0, 0.0), c(0.0, 0.0));
        for (x, wk, wg) in GK {
            for s in if x == 0.0 { &[0.0][..] } else { &[-1.0, 1.0][..] } {
                env.vars.push(('x', c(m + s * x * h, 0.0)));
                let v = num(f, env);
                env.vars.pop();
                let v = v?;
                if !v.fini() {
                    return Err("La fonction à intégrer n’est pas définie partout entre les bornes.".into());
                }
                k = k + c(v.re * wk, v.im * wk);
                g = g + c(v.re * wg, v.im * wg);
            }
        }
        Ok(((k - g).abs() * h.abs(), a, b, c(k.re * h, k.im * h)))
    };
    if a == b {
        return Ok(c(0.0, 0.0));
    }
    let mut t = (0..8)
        .map(|i| morceau(a + (b - a) * i as f64 / 8.0, a + (b - a) * (i + 1) as f64 / 8.0, env))
        .collect::<R<Vec<_>>>()?;
    for _ in 0..600 {
        let (err, total, masse) = t.iter().fold((0.0, c(0.0, 0.0), 0.0), |s, x| (s.0 + x.0, s.1 + x.3, s.2 + x.3.abs()));
        if err <= 1e-11 * masse + 1e-300 {
            return Ok(total);
        }
        let pire = (0..t.len()).max_by(|&i, &j| t[i].0.total_cmp(&t[j].0)).unwrap_or(0);
        let (_, a, b, _) = t.swap_remove(pire);
        let m = (a + b) / 2.0;
        t.push(morceau(a, m, env)?);
        t.push(morceau(m, b, env)?);
    }
    Err("Cette intégrale ne converge pas, ou trop lentement pour être calculée.".into())
}

fn sinus(q: Rat) -> Option<X> {
    if 12 % q.d != 0 || q.d == 12 {
        return None;
    }
    let k = q.n.rem_euclid(2 * q.d) * (12 / q.d);
    let (k, neg) = if k >= 12 { (k - 12, true) } else { (k, false) };
    let moitie = |n: i128| X::int(n).rac()?.mul(&X::rat(Rat::new(1, 2)?));
    let v = match k.min(12 - k) {
        0 => X::int(0),
        2 => moitie(1)?,
        3 => moitie(2)?,
        4 => moitie(3)?,
        _ => X::int(1),
    };
    Some(if neg { v.neg() } else { v })
}

fn cosinus(q: Rat) -> Option<X> {
    sinus(q.add(Rat::new(1, 2)?)?)
}

fn fonction_exacte(f: F, x: &X, deg: bool) -> R<Option<X>> {
    let tour = |x: &X| if deg { x.as_rat()?.mul(Rat::new(1, 180)?) } else { x.multiple_de_pi() };
    let angle = |q: Rat| if deg { Some(X::rat(q.mul(Rat::int(180))?)) } else { X::rat(q).mul(&X::pi()) };
    Ok(match f {
        F::Sin => tour(x).and_then(sinus),
        F::Cos => tour(x).and_then(cosinus),
        F::Tan => {
            let Some((s, k)) = tour(x).and_then(|q| Some((sinus(q)?, cosinus(q)?))) else { return Ok(None) };
            if k.nul() {
                return Err("La tangente n’est pas définie pour cet angle.".into());
            }
            s.div(&k)
        }
        F::Asin | F::Acos | F::Atan => (-6..=12).find_map(|k| {
            let q = Rat::new(k, 12)?;
            let (dans, v) = match f {
                F::Asin => (k <= 6, sinus(q)?),
                F::Acos => (k >= 0, cosinus(q)?),
                _ => (k.abs() < 6, sinus(q)?.div(&cosinus(q)?)?),
            };
            (dans && v == *x).then(|| angle(q))?
        }),
        F::Ln => x.exposant_de_e().map(|k| X::int(k as i128)),
        F::Log => (-30..=30).find(|k| X::int(10).puissance(*k).as_ref() == Some(x)).map(X::int),
        F::Exp => exp_exacte(x),
        F::Rac => x.rac(),
        F::Conj => Some(x.conj()),
        F::Re => Some(x.partie(false)),
        F::Im => Some(x.partie(true)),
        F::Det | F::Transp | F::Rang => return Err(MATRICE.into()),
        F::Abs if x.reel() => Some(if x.num().re < 0.0 { x.neg() } else { x.clone() }),
        F::Abs => {
            let (a, b) = (x.partie(false), x.partie(true));
            (|| a.mul(&a)?.add(&b.mul(&b)?)?.rac())()
        }
        F::Arg if x.nul() => return Err("0 n’a pas d’argument.".into()),
        F::Arg => (|| {
            let m = fonction_exacte(F::Abs, x, deg).ok()??;
            let z = x.num();
            let q = Rat::new((z.im.atan2(z.re) / PI * 12.0).round() as i128, 12)?;
            let u = cosinus(q)?.add(&sinus(q)?.mul(&X::i())?)?;
            (u.mul(&m)? == *x).then(|| angle(q))?
        })(),
    })
}

fn exp_exacte(x: &X) -> Option<X> {
    let reel = X::e(x.partie(false).as_int()?.try_into().ok()?);
    let q = x.partie(true).multiple_de_pi()?;
    reel.mul(&cosinus(q)?.add(&sinus(q)?.mul(&X::i())?)?)
}

pub fn exacte(e: &E, env: &mut Env) -> R<Option<X>> {
    env.payer()?;
    Ok(match e {
        E::Nb(q) => Some(X::rat(*q)),
        E::Pi => Some(X::pi()),
        E::Eu => Some(X::e(1)),
        E::I => Some(X::i()),
        E::Var(x) => env.vx.iter().rev().find(|v| v.0 == *x).map(|v| v.1.clone()),
        E::Ref(n) => env.reference(*n)?.x.clone(),
        E::V(v) => v.x.clone(),
        E::Mat(..) => None,
        E::Neg(a) => exacte(a, env)?.map(|a| a.neg()),
        E::Bin(op, a, b) => {
            let (a, b) = (exacte(a, env)?, exacte(b, env)?);
            if *op == '÷' && b.as_ref().is_some_and(X::nul) {
                return Err(DIV0.into());
            }
            let (Some(a), Some(b)) = (a, b) else { return Ok(None) };
            match op {
                '+' => a.add(&b),
                '−' => a.sub(&b),
                '×' => a.mul(&b),
                '÷' => a.div(&b),
                _ if a.nul() && b.reel() && b.num().re < 0.0 => return Err(DIV0.into()),
                _ => puissance_exacte(&a, &b),
            }
        }
        E::F(f, a) => match exacte(a, env)? {
            Some(x) => fonction_exacte(*f, &x, env.deg)?,
            None => None,
        },
        E::Fact(a) => exacte(a, env)?.and_then(|x| x.as_int()).filter(|n| (0..=33).contains(n)).map(|n| X::int((1..=n).product())),
        E::Int(k) => {
            let (a, b) = (exacte(&k[0], env)?, exacte(&k[1], env)?);
            let (Some(a), Some(b)) = (a, b) else { return Ok(None) };
            let Some(p) = polynome(&k[2], 'x', env)? else { return Ok(None) };
            (|| {
                let mut s = X::default();
                for (n, coef) in p.iter().enumerate() {
                    let n = n as i128 + 1;
                    let d = b.puissance(n)?.sub(&a.puissance(n)?)?;
                    s = s.add(&coef.x.as_ref()?.mul(&d)?.mul(&X::rat(Rat::new(1, n)?))?)?;
                }
                Some(s)
            })()
        }
        E::Som(k) => {
            let (a, b) = (exacte(&k[0], env)?, exacte(&k[1], env)?);
            let (Some(a), Some(b)) = (a.and_then(|a| a.as_int()), b.and_then(|b| b.as_int())) else { return Ok(None) };
            if b.saturating_sub(a) > 2000 {
                return Ok(None);
            }
            let mut s = X::default();
            for n in a..=b {
                env.vx.push(('n', X::int(n)));
                let t = exacte(&k[2], env);
                env.vx.pop();
                let Some(t) = t?.and_then(|t| s.add(&t)) else { return Ok(None) };
                s = t;
            }
            Some(s)
        }
        E::Der(k) => {
            let d = derivee(&k[0], env.deg)?;
            let Some(a) = exacte(&k[1], env)? else { return Ok(None) };
            env.vars.push(('x', a.num()));
            let definie = num(&k[0], env);
            env.vars.pop();
            definie?;
            env.vx.push(('x', a));
            let r = exacte(&d, env);
            env.vx.pop();
            r?
        }
    })
}

fn puissance_exacte(a: &X, b: &X) -> Option<X> {
    if a.exposant_de_e() == Some(1) {
        return exp_exacte(b);
    }
    let q = b.as_rat()?;
    if q.d == 1 {
        return a.puissance(q.n);
    }
    if a.num().re < 0.0 || !a.reel() {
        return None;
    }
    if q.d == 2 {
        return a.puissance(q.n)?.rac();
    }
    let r = a.as_rat()?;
    let racine = |n: i128| {
        let k = (n as f64).powf(1.0 / q.d as f64).round() as i128;
        (k.checked_pow(q.d.try_into().ok()?)? == n).then_some(k)
    };
    X::rat(Rat::new(racine(r.n)?, racine(r.d)?)?).puissance(q.n)
}

const DEGRE_MAX: usize = 30;

pub fn polynome(e: &E, x: char, env: &mut Env) -> R<Option<Vec<Val>>> {
    if !e.depend(x) {
        let lie = env.vars.iter().map(|v| v.0).chain(env.vx.iter().map(|v| v.0)).any(|v| e.depend(v));
        if lie {
            return Ok(exacte(e, env)?.map(|x| vec![Val::exact(x)]));
        }
        return Ok(Some(vec![evaluer(e, env)?]));
    }
    let zero = || Val::exact(X::int(0));
    let produit = |a: &[Val], b: &[Val]| {
        let mut r = vec![zero(); a.len() + b.len() - 1];
        for (i, u) in a.iter().enumerate() {
            for (j, v) in b.iter().enumerate() {
                r[i + j] = r[i + j].add(&u.mul(v));
            }
        }
        r
    };
    let mut r = match e {
        E::Var(_) => vec![zero(), Val::exact(X::int(1))],
        E::Neg(a) => match polynome(a, x, env)? {
            Some(p) => p.iter().map(Val::neg).collect(),
            None => return Ok(None),
        },
        E::Bin('^', a, n) => {
            let n = if n.depend(x) { None } else { exacte(n, env)?.and_then(|n| n.as_int()) };
            let Some(n) = n.filter(|n| (0..=DEGRE_MAX as i128).contains(n)) else { return Ok(None) };
            let Some(p) = polynome(a, x, env)? else { return Ok(None) };
            if (p.len() - 1) * n as usize > DEGRE_MAX {
                return Ok(None);
            }
            (0..n).fold(vec![Val::exact(X::int(1))], |r, _| produit(&r, &p))
        }
        E::Bin(op, a, b) => {
            if *op == '÷' && b.depend(x) {
                return Ok(None);
            }
            let (Some(a), Some(b)) = (polynome(a, x, env)?, polynome(b, x, env)?) else { return Ok(None) };
            match op {
                '÷' if b[0].nul() => return Err(DIV0.into()),
                '÷' => a.iter().map(|u| u.div(&b[0])).collect(),
                '×' if a.len() + b.len() > DEGRE_MAX + 2 => return Ok(None),
                '×' => produit(&a, &b),
                _ => (0..a.len().max(b.len()))
                    .map(|i| {
                        let (u, v) = (a.get(i).cloned().unwrap_or_else(zero), b.get(i).cloned().unwrap_or_else(zero));
                        if *op == '+' { u.add(&v) } else { u.add(&v.neg()) }
                    })
                    .collect(),
            }
        }
        _ => return Ok(None),
    };
    while r.len() > 1 && r.last().is_some_and(Val::nul) {
        r.pop();
    }
    Ok(Some(r))
}

pub fn evaluer(e: &E, env: &mut Env) -> R<Val> {
    if let Some(x) = exacte(e, env)? {
        let v = Val::exact(x);
        if v.z.fini() {
            return Ok(v);
        }
    }
    let mut z = num(e, env)?;
    if !z.fini() {
        return Err("Ce résultat est trop grand pour être calculé.".into());
    }
    if z.im.abs() < 1e-14 * z.re.abs() {
        z.im = 0.0;
    } else if z.re.abs() < 1e-14 * z.im.abs() {
        z.re = 0.0;
    }
    Ok(Val::approx(z))
}

pub fn calculer(r: &Row, deg: bool, refs: &[Res]) -> R<Res> {
    let mut env = Env::new(deg, refs);
    Ok(match reduire(&analyser(r)?, &mut env)? {
        Forme::N(e) => Res::Nb(evaluer(&e, &mut env)?),
        Forme::M(m) if m.v.iter().all(|v| v.z.fini()) => Res::Mat(m),
        Forme::M(_) => return Err("Ce résultat est trop grand pour être calculé.".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saisie::{contient_virgule, lire};

    fn res(t: &str, deg: bool) -> String {
        let r = lire(t);
        match calculer(&r, deg, &[Res::Nb(Val::exact(X::int(792)))]) {
            Ok(v) => {
                let (s, p, _) = v.ecrire(contient_virgule(&r));
                format!("{s} {p}").replace('\u{202f}', " ")
            }
            Err(e) => format!("! {e}"),
        }
    }

    #[test]
    fn valeurs_exactes() {
        let mut rates = vec![];
        for (t, attendu) in [
            ("\\f{12!}{5!×7!}", "= 792"),
            ("(3+2i)(1−i)", "= 5 − i"),
            ("\\r{r1}", "= 6\\r{22}"),
            ("\\f{1}{3}+\\f{1}{6}", "= \\f{1}{2}"),
            ("0,1+0,2", "= 0,3"),
            ("2+3×4", "= 14"),
            ("−3\\p{2}", "= −9"),
            ("(−3)\\p{2}", "= 9"),
            ("2\\p{−3}", "= \\f{1}{8}"),
            ("8\\p{\\f{2}{3}}", "= 4"),
            ("4\\p{0,5}", "= 2"),
            ("\\r{\\f{1}{2}}", "= \\f{\\r{2}}{2}"),
            ("\\r{−4}", "= 2i"),
            ("\\f{1}{1+\\r{2}}", "= −1 + \\r{2}"),
            ("\\f{1}{1+\\r{2}+\\r{3}}", "= \\f{2 + \\r{2} − \\r{6}}{4}"),
            ("(1+i)\\p{4}", "= −4"),
            ("\\f{1}{2−i}", "= \\f{2}{5} + \\f{i}{5}"),
            ("sin(\\f{π}{3})", "= \\f{\\r{3}}{2}"),
            ("cos(\\f{5π}{6})", "= −\\f{\\r{3}}{2}"),
            ("tan(\\f{π}{4})", "= 1"),
            ("sin\\p{2}(\\f{π}{4})", "= \\f{1}{2}"),
            ("sin2π", "= 0"),
            ("arctan(1)", "= \\f{π}{4}"),
            ("arccos(−\\f{1}{2})", "= \\f{2π}{3}"),
            ("ln(e\\p{3})", "= 3"),
            ("e\\p{iπ}", "= −1"),
            ("log(0,001)", "= −3"),
            ("abs(3+4i)", "= 5"),
            ("arg(1+i\\r{3})", "= \\f{π}{3}"),
            ("conj(2−3i)", "= 2 + 3i"),
            ("2π\\p{2}÷π", "= 2π"),
            ("\\f{1}{π}", "= \\f{1}{π}"),
            ("\\s{1}{100}{n}", "= 5050"),
            ("\\i{0}{1}{x\\p{2}}", "= \\f{1}{3}"),
            ("\\s{1}{3}{\\i{0}{1}{nx}}", "= 3"),
            ("\\d{sin(x)}{\\f{π}{3}}", "= \\f{1}{2}"),
            ("\\d{x\\p{3}}{2}", "= 12"),
            ("6÷2(1+2)", "= 9"),
            ("3\\r{2}×\\r{8}", "= 12"),
            ("20000", "= 20 000"),
            ("\\f{1}{7}−\\f{1}{7}", "= 0"),
            ("\\f{−1+\\r{5}}{2}", "= \\f{−1 + \\r{5}}{2}"),
        ] {
            let r = res(t, false);
            if r != attendu {
                rates.push(format!("{t} : {r} au lieu de {attendu}"));
            }
        }
        assert!(rates.is_empty(), "{}", rates.join("\n"));
        assert_eq!(res("sin(30)", true), "= \\f{1}{2}");
        assert_eq!(res("arcsin(1)", true), "= 90");
        assert_eq!(res("\\d{sin(x)}{0}", true), "= \\f{π}{180}");
    }

    #[test]
    fn valeurs_approchees() {
        for (t, attendu) in [
            ("\\f{ln(7)}{cos(\\f{π}{6})}", "≈ 2,246943497"),
            ("\\i{0}{π}{sin(x)}", "≈ 2"),
            ("\\i{−1}{1}{e\\p{−x\\p{2}}}", "≈ 1,493648266"),
            ("\\i{0}{1}{\\f{1}{\\r{x}}}", "≈ 2"),
            ("\\i{−1}{2}{abs(x)}", "≈ 2,5"),
            ("\\i{1}{e}{\\f{1}{x}}", "≈ 1"),
            ("\\i{3}{0}{exp(x)}", "≈ −19,08553692"),
            ("\\s{1}{3}{\\i{0}{1}{sin(nx)}}", "≈ 1,831101945"),
            ("2\\p{200}", "≈ 1,606938044 × 10\\p{60}"),
            ("40!", "≈ 8,159152832 × 10\\p{47}"),
            ("ln(2)÷1000000", "≈ 6,931471806 × 10\\p{−7}"),
            ("\\s{0}{10000}{\\f{1}{2\\p{n}}}", "≈ 2"),
        ] {
            assert_eq!(res(t, false), attendu, "{t}");
        }
    }

    #[test]
    fn erreurs() {
        for t in [
            "\\f{1}{0}", "ln(0)", "ln(−2)", "tan(\\f{π}{2})", "\\i{−1}{1}{\\f{1}{x}}", "\\i{−1}{2}{\\f{1}{x}}", "\\i{−1}{2}{\\f{1}{x\\p{2}}}", "\\i{0}{1}{\\f{1}{x}}",
            "\\f{ln(7)}{\\r{2}\\r{2}−2}", "(2,5)!", "171!", "\\f{}{2}", "2+", "2)", "1,2,3", "r9", "\\s{1}{1000000000}{n}", "\\d{abs(x)}{0}", "\\d{ln(x)}{−1}", "arcsin(2)",
            "x=2", "x+1", "()", "(−8)\\p{\\f{1}{3}}", "0\\p{−1}", "sin\\p{−1}(1)", "+", "9999999999999999999999999999999999999999999",
        ] {
            let r = res(t, false);
            assert!(r.starts_with('!'), "{t} donne {r}");
        }
        assert!(calculer(&vec![Item::C('('); 5000], false, &[]).is_err());
    }
}
