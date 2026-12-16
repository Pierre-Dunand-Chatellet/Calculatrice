use crate::calcul::{analyser, bin, exacte, num, polynome, Env, Val, E, R};
use crate::exact::{c, complexe, nombre, Rat, C, X};
use crate::matrice::Res;
use crate::saisie::{Item, Row};

pub enum Etape {
    Texte(String),
    Maths(String),
}
use Etape::{Maths, Texte};

pub struct Courbe {
    f: E,
    pub inconnue: char,
    pub depart: [[f64; 2]; 2],
    pub nuage: Vec<[f64; 2]>,
    pub points: Vec<Option<[f64; 2]>>,
    pub x: [f64; 2],
    pub y: [f64; 2],
    pub racines: Vec<(f64, String, bool)>,
}

pub struct Resolution {
    pub inconnue: char,
    pub noms: Vec<String>,
    pub etapes: Vec<Etape>,
    pub solutions: Vec<Val>,
    pub verdict: String,
    pub intervalle: bool,
    pub courbe: Option<Courbe>,
}

pub struct Reglages<'a> {
    pub deg: bool,
    pub complexes: bool,
    pub rayon: f64,
    pub refs: &'a [Res],
}

const AFFICHEES: usize = 12;
pub const PLUSIEURS: &str = "Plusieurs inconnues";

impl Courbe {
    pub fn nouvelle(f: E, inconnue: char, x: [f64; 2], y: [f64; 2], racines: Vec<(f64, String, bool)>, nuage: Vec<[f64; 2]>, env: &mut Env) -> Courbe {
        let points = echantillon(&f, inconnue, x, env);
        Courbe { f, inconnue, depart: [x, y], nuage, points, x, y, racines }
    }

    pub fn cadrer(&mut self, x: [f64; 2], y: [f64; 2], env: &mut Env) {
        let correct = |b: [f64; 2]| {
            let (l, m) = (b[1] - b[0], b[0].abs().max(b[1].abs()));
            l.is_finite() && m < 1e12 && l > 1e-9 * m.max(1e-3)
        };
        if correct(x) && correct(y) {
            (self.x, self.y) = (x, y);
            self.points = echantillon(&self.f, self.inconnue, x, env);
        }
    }
}

fn echantillon(f: &E, x: char, bornes: [f64; 2], env: &mut Env) -> Vec<Option<[f64; 2]>> {
    env.vars.push((x, c(0.0, 0.0)));
    let k = env.vars.len() - 1;
    let n = if f.lourde() { 120 } else { 900 };
    let points = (0..=n)
        .map(|j| {
            let t = bornes[0] + (bornes[1] - bornes[0]) * j as f64 / n as f64;
            env.vars[k].1 = c(t, 0.0);
            num(f, env).ok().filter(|z| z.im.abs() <= 1e-12 * z.re.abs().max(1e-3) && z.re.is_finite()).map(|z| [t, z.re])
        })
        .collect();
    env.vars.pop();
    points
}

pub fn separer(r: &Row) -> R<(E, bool)> {
    let egal: Vec<usize> = (0..r.len()).filter(|&k| r[k] == Item::C('=')).collect();
    let (g, d) = match egal[..] {
        [] => (analyser(r)?, E::Nb(Rat::int(0))),
        [k] => (analyser(&r[..k])?, analyser(&r[k + 1..])?),
        _ => return Err("Une équation n’a qu’un seul signe =.".into()),
    };
    let droite_nulle = d == E::Nb(Rat::int(0));
    Ok((if droite_nulle { g } else { bin('−', g, d) }, droite_nulle))
}

pub fn resoudre(r: &Row, o: &Reglages) -> R<Resolution> {
    let (f, droite_nulle) = separer(r)?;
    let mut lettres = vec![];
    f.libres(&mut lettres);
    lettres.sort();
    lettres.dedup();
    let x = match lettres[..] {
        [x] => x,
        [] => return Err("Il n’y a pas d’inconnue : ajoutez une lettre, par exemple x.".into()),
        _ => return Err(format!("{PLUSIEURS} ({}) : appuyez sur Entrée pour ajouter une équation.", lettres.iter().map(char::to_string).collect::<Vec<_>>().join(", "))),
    };
    let mut res = une_inconnue(&f, x, droite_nulle, o)?;
    let reelles: Vec<&Val> = res.solutions.iter().filter(|v| v.z.im == 0.0).collect();
    res.courbe = tracer(&f, x, &reelles, o, res.intervalle);
    Ok(res)
}

pub fn une_inconnue(f: &E, x: char, droite_nulle: bool, o: &Reglages) -> R<Resolution> {
    match polynome(f, x, &mut Env::new(o.deg, o.refs))? {
        Some(p) => polynomiale(f, p, x, droite_nulle, o),
        None => generale(f, x, o),
    }
}

pub fn ecrire_val(v: &Val) -> String {
    v.ecrire(false).1
}

fn produit(v: &Val, suite: &str) -> String {
    if suite.is_empty() {
        return ecrire_val(v);
    }
    let t = ecrire_val(v);
    match t.as_str() {
        "1" => suite.into(),
        "−1" => format!("−{suite}"),
        _ if t.contains(" + ") || t.contains(" − ") => format!("({t}){suite}"),
        _ => format!("{t}{suite}"),
    }
}

fn facteur(v: &Val) -> String {
    let t = ecrire_val(v);
    if t.starts_with('−') || t.contains(' ') { format!("({t})") } else { t }
}

pub fn ecrire_polynome(p: &[Val], x: char) -> String {
    let lettre = |n: usize| match n {
        0 => String::new(),
        1 => x.to_string(),
        _ => format!("{x}\\p{{{n}}}"),
    };
    combinaison(p.iter().enumerate().rev().map(|(n, v)| (v, lettre(n))))
}

pub fn combinaison<'a>(termes: impl Iterator<Item = (&'a Val, String)>) -> String {
    let mut s = String::new();
    for (v, nom) in termes.filter(|t| !t.0.nul()) {
        let t = produit(v, &nom);
        s += &match (s.is_empty(), t.strip_prefix('−')) {
            (true, _) => t,
            (_, Some(t)) => format!(" − {t}"),
            _ => format!(" + {t}"),
        };
    }
    if s.is_empty() { "0".into() } else { s }
}

fn compte(n: usize, quoi: &str) -> String {
    match n {
        0 => format!("Aucune solution {quoi}."),
        1 => format!("Une seule solution {quoi}."),
        _ => format!("{n} solutions {quoi}s."),
    }
}

fn polynomiale(f: &E, p: Vec<Val>, x: char, range: bool, o: &Reglages) -> R<Resolution> {
    let mut etapes = vec![];
    if !range && p.len() > 1 {
        etapes.push(Texte("On met tout du même côté.".into()));
        etapes.push(Maths(format!("{} = 0", ecrire_polynome(&p, x))));
    }
    let mut solutions = vec![];
    match p.len() {
        1 => {
            let vrai = p[0].nul();
            etapes.push(Texte(format!("{x} disparaît quand on simplifie.")));
            etapes.push(Maths(format!("{} = 0", ecrire_val(&p[0]))));
            let verdict = if vrai { format!("Toujours vrai : toutes les valeurs de {x} conviennent.") } else { "Toujours faux : aucune solution.".into() };
            return Ok(Resolution { inconnue: x, noms: vec![], etapes, solutions, verdict, intervalle: false, courbe: None });
        }
        2 => {
            etapes.push(Texte(format!("Équation du premier degré : on isole {x}.")));
            if !p[0].nul() && ecrire_val(&p[1]) != "1" {
                etapes.push(Maths(format!("{} = {}", produit(&p[1], &x.to_string()), ecrire_val(&p[0].neg()))));
            }
            solutions.push(p[0].neg().div(&p[1]));
        }
        3 => second_degre(&p, x, o, &mut etapes, &mut solutions),
        _ => {
            let reste = racines_evidentes(p.clone(), x, &mut etapes, &mut solutions);
            match reste.len() {
                1 => {}
                2 => solutions.push(reste[0].neg().div(&reste[1])),
                3 => second_degre(&reste, x, o, &mut etapes, &mut solutions),
                _ => {
                    etapes.push(Texte(format!("Degré {} : on cherche les solutions par approximations, puis leur forme exacte quand elle se reconnaît.", reste.len() - 1)));
                    solutions.extend(racines_numeriques(&reste)?.into_iter().map(|z| {
                        let exact = (z.im == 0.0).then(|| reconnaitre(f, x, z.re, o)).flatten();
                        exact.map_or(Val::approx(z), Val::exact)
                    }));
                }
            }
        }
    }
    let mut uniques: Vec<Val> = vec![];
    for s in solutions {
        if !uniques.iter().any(|u| u == &s || (u.x.is_none() && s.x.is_none() && (u.z - s.z).abs() <= 1e-9 * s.z.abs())) {
            uniques.push(s);
        }
    }
    if uniques.iter().any(|s| !s.z.fini()) {
        return Err("Les nombres de cette équation sont trop grands.".into());
    }
    uniques.sort_by(|a, b| a.z.re.total_cmp(&b.z.re).then(a.z.im.total_cmp(&b.z.im)));
    let total = uniques.len();
    if !o.complexes {
        uniques.retain(|s| s.z.im == 0.0);
    }
    let caches = total - uniques.len();
    let mut verdict = if o.complexes {
        if total == 1 { "Une seule solution.".into() } else { format!("{total} solutions, complexes comprises.") }
    } else {
        compte(uniques.len(), "réelle")
    };
    if caches > 0 {
        verdict += &format!(" Choisissez « complexes » pour voir {}.", if caches == 1 { "l’autre".into() } else { format!("les {caches} autres") });
    }
    Ok(Resolution { inconnue: x, noms: vec![], etapes, solutions: uniques, verdict, intervalle: false, courbe: None })
}

fn second_degre(p: &[Val], x: char, o: &Reglages, etapes: &mut Vec<Etape>, sol: &mut Vec<Val>) {
    let (cc, b, a) = (&p[0], &p[1], &p[2]);
    let quatre = Val::exact(X::int(4));
    let deux_a = a.mul(&Val::exact(X::int(2)));
    let delta = b.mul(b).add(&quatre.mul(a).mul(cc).neg());
    etapes.push(Texte("Équation du second degré : on calcule le discriminant.".into()));
    etapes.push(Maths("Δ = b\\p{2} − 4ac".into()));
    let signe = if delta.x.is_some() { "=" } else { "≈" };
    etapes.push(Maths(format!("Δ = {}\\p{{2}} − 4 × {} × {} {signe} {}", facteur(b), facteur(a), facteur(cc), ecrire_val(&delta))));
    if delta.nul() {
        etapes.push(Texte("Δ est nul : il y a une solution double.".into()));
        let v = b.neg().div(&deux_a);
        etapes.push(Maths(format!("{x} = −\\f{{b}}{{2a}} = {}", ecrire_val(&v))));
        sol.push(v);
        return;
    }
    let reel = delta.z.im == 0.0;
    let positif = reel && delta.z.re > 0.0;
    if reel && !positif && !o.complexes {
        etapes.push(Texte("Δ est négatif : il n’y a pas de solution réelle.".into()));
    } else {
        let (texte, racine) = match (reel, positif) {
            (true, true) => ("Δ est positif : il y a deux solutions réelles.", "\\r{Δ}"),
            (true, false) => ("Δ est négatif : il y a deux solutions complexes.", "i\\r{−Δ}"),
            _ => ("Δ n’est pas réel : il y a deux solutions complexes.", "\\r{Δ}"),
        };
        etapes.push(Texte(texte.into()));
        let general = format!("{x} = \\f{{−b ± {racine}}}{{2a}}");
        let r = delta.rac();
        if r.x.is_some() && b.x.is_some() && deux_a.x.is_some() {
            let debut = if b.nul() { String::new() } else { format!("{} ", ecrire_val(&b.neg())) };
            let haut = format!("{debut}± {}", ecrire_val(&r));
            let calcule = if ecrire_val(&deux_a) == "1" { haut } else { format!("\\f{{{haut}}}{{{}}}", ecrire_val(&deux_a)) };
            etapes.push(Maths(format!("{general} = {calcule}")));
        } else {
            etapes.push(Maths(general));
        }
    }
    let r = delta.rac();
    if r.x.is_none() && reel && positif && b.z.im == 0.0 {
        let q = -0.5 * (b.z.re + r.z.re.copysign(b.z.re));
        sol.push(Val::approx(c(q / a.z.re, 0.0)));
        sol.push(Val::approx(c(cc.z.re / q, 0.0)));
        return;
    }
    for s in [r.neg(), r] {
        sol.push(b.neg().add(&s).div(&deux_a));
    }
}

fn racines_evidentes(mut p: Vec<Val>, x: char, etapes: &mut Vec<Etape>, sol: &mut Vec<Val>) -> Vec<Val> {
    let mut facteurs = String::new();
    loop {
        if p.len() <= 3 {
            return p;
        }
        let Some(r) = racine_rationnelle(&p) else { return p };
        let v = Val::exact(X::rat(r));
        let mut q = vec![];
        let mut reste = Val::exact(X::int(0));
        for coef in p.iter().rev() {
            reste = reste.mul(&v).add(coef);
            q.push(reste.clone());
        }
        q.pop();
        q.reverse();
        if q.iter().any(|v| v.x.is_none()) {
            return p;
        }
        p = q;
        facteurs += &if r.n == 0 { x.to_string() } else { format!("({x} {} {})", if r.n > 0 { "−" } else { "+" }, ecrire_val(&if r.n > 0 { v.clone() } else { v.neg() })) };
        let deja = sol.contains(&v);
        etapes.push(Texte(format!("{} est une solution{} : on factorise.", crate::saisie::texte(&crate::saisie::lire(&ecrire_val(&v))), if deja { " de plus" } else { " évidente" })));
        etapes.push(Maths(format!("{facteurs}({}) = 0", ecrire_polynome(&p, x))));
        sol.push(v);
    }
}

fn racine_rationnelle(p: &[Val]) -> Option<Rat> {
    let q: Vec<Rat> = p.iter().map(|v| v.x.as_ref()?.as_rat()).collect::<Option<_>>()?;
    if q[0].n == 0 {
        return Some(Rat::int(0));
    }
    let commun = q.iter().try_fold(1i128, |m, r| Rat::new(m, r.d)?.n.checked_mul(r.d))?;
    let z: Vec<i128> = q.iter().map(|r| r.n.checked_mul(commun / r.d)).collect::<Option<_>>()?;
    let diviseurs = |n: i128| {
        let n = n.unsigned_abs();
        let petits: Vec<u128> = (1..=1000u128).take_while(|k| k * k <= n).filter(|k| n % k == 0).collect();
        let mut tous: Vec<i128> = petits.iter().flat_map(|k| [*k as i128, (n / k) as i128]).collect();
        tous.sort();
        tous.dedup();
        tous
    };
    let (hauts, bas) = (diviseurs(z[0]), diviseurs(*z.last()?));
    if hauts.len() * bas.len() > 20_000 {
        return None;
    }
    let mut candidats: Vec<Rat> = bas.iter().flat_map(|b| hauts.iter().filter_map(move |h| Rat::new(*h, *b))).collect();
    candidats.sort_by(|a, b| a.f64().total_cmp(&b.f64()));
    candidats.dedup();
    candidats.into_iter().flat_map(|r| [r, r.neg()]).find(|r| {
        let mut s = Rat::int(0);
        for coef in z.iter().rev() {
            let Some(t) = s.mul(*r).and_then(|t| t.add(Rat::int(*coef))) else { return false };
            s = t;
        }
        s.n == 0
    })
}

fn racines_numeriques(p: &[Val]) -> R<Vec<C>> {
    let n = p.len() - 1;
    let tete = p[n].z;
    let a: Vec<C> = p.iter().map(|v| v.z / tete).collect();
    let rayon = (0..n).map(|k| 2.0 * a[k].abs().powf(1.0 / (n - k) as f64)).fold(0.0, f64::max);
    let mut z: Vec<C> = (0..n)
        .map(|k| {
            let t = std::f64::consts::TAU * k as f64 / n as f64 + 0.4;
            c(rayon * 0.6 * t.cos(), rayon * 0.6 * t.sin())
        })
        .collect();
    for _ in 0..3000 {
        let mut ecart = 0.0f64;
        for k in 0..n {
            let v = a.iter().rev().fold(c(0.0, 0.0), |s, q| s * z[k] + *q);
            let d = (0..n).filter(|j| *j != k).fold(c(1.0, 0.0), |m, j| m * (z[k] - z[j]));
            if d.abs() == 0.0 {
                z[k] = z[k] + c(rayon * 1e-9, rayon * 1e-9);
                ecart = 1.0;
                continue;
            }
            let pas = v / d;
            z[k] = z[k] - pas;
            ecart = ecart.max(pas.abs() / rayon);
        }
        if ecart < 1e-16 {
            break;
        }
    }
    if z.iter().any(|z| !z.fini()) {
        return Err("Les nombres de cette équation sont trop grands.".into());
    }
    let reels = p.iter().all(|v| v.z.im == 0.0);
    let mut groupes: Vec<Vec<C>> = vec![];
    for v in z {
        match groupes.iter_mut().find(|g| (g[0] - v).abs() < 3e-4 * rayon) {
            Some(g) => g.push(v),
            None => groupes.push(vec![v]),
        }
    }
    Ok(groupes
        .into_iter()
        .flat_map(|g| {
            let m = g.iter().fold(c(0.0, 0.0), |s, v| s + *v) / c(g.len() as f64, 0.0);
            let etendue = g.iter().map(|v| (*v - m).abs()).fold(0.0, f64::max);
            let valeur = |z: C| a.iter().rev().fold(c(0.0, 0.0), |s, q| s * z + *q).abs();
            let multiple = g.len() > 1 && valeur(m) <= 1e-13 * a.iter().enumerate().map(|(k, q)| q.abs() * m.abs().powi(k as i32)).sum::<f64>();
            if g.len() == 1 || (multiple && etendue > 0.0) { vec![m] } else { g }
        })
        .map(|mut v| {
            if reels && v.im.abs() < 1e-10 * rayon {
                v.im = 0.0;
            }
            if v.re.abs() < 1e-14 * rayon {
                v.re = 0.0;
            }
            v
        })
        .collect())
}

fn reconnaitre(f: &E, x: char, v: f64, o: &Reglages) -> Option<X> {
    let fraction = |v: f64, max: i128| {
        (1..=max).find_map(|d| {
            let n = (v * d as f64).round();
            (n.abs() < 1e12 && (v * d as f64 - n).abs() < 1e-8 * d as f64 * v.abs().max(1e-3)).then(|| Rat::new(n as i128, d))?
        })
    };
    let pi = std::f64::consts::PI;
    let mut candidats = vec![];
    candidats.extend(fraction(v, 200).map(X::rat));
    candidats.extend(fraction(v / pi, 12).and_then(|q| X::rat(q).mul(&X::pi())));
    candidats.extend(fraction(v * v, 100).and_then(|q| X::rat(q).rac()).map(|r| if v < 0.0 { r.neg() } else { r }));
    if v > 0.0 && (v.ln() - v.ln().round()).abs() < 1e-8 && v.ln().abs() < 100.0 {
        candidats.push(X::e(v.ln().round() as i16));
    }
    candidats.into_iter().find(|k| {
        let mut env = Env::new(o.deg, o.refs);
        env.vx.push((x, k.clone()));
        matches!(exacte(f, &mut env), Ok(Some(r)) if r.nul())
    })
}

fn generale(f: &E, x: char, o: &Reglages) -> R<Resolution> {
    let a = o.rayon;
    let lourde = f.lourde();
    let n: i64 = if lourde { 400 } else { (a * 40.0).clamp(4000.0, 20000.0) as i64 };
    let h = a / n as f64;
    let mut env = Env::new(o.deg, o.refs);
    env.budget = 12_000_000;
    env.vars.push((x, c(0.0, 0.0)));
    let mut derniere = None;
    let mut g = |t: f64| -> Option<f64> {
        env.vars[0].1 = c(t, 0.0);
        match num(f, &mut env) {
            Ok(z) if z.im.abs() <= 1e-12 * z.re.abs().max(1e-3) && z.re.is_finite() => Some(z.re),
            Ok(_) => None,
            Err(e) => {
                derniere = Some(e);
                None
            }
        }
    };
    let pts: Vec<(f64, Option<f64>)> = (-n..=n).map(|k| k as f64 * h).map(|t| (t, g(t))).collect();
    let definis = pts.iter().filter(|p| p.1.is_some()).count();
    let nuls = pts.iter().filter(|p| p.1 == Some(0.0)).count();
    let presque = pts.iter().filter(|p| p.1.is_some_and(|v| v.abs() < 1e-13)).count();
    let mut etapes = vec![
        Texte(format!("Pas de formule toute faite pour cette équation : on cherche les valeurs de {x} où les deux côtés sont égaux.")),
    ];
    let fini = |etapes: Vec<Etape>, solutions, verdict| Ok(Resolution { inconnue: x, noms: vec![], etapes, solutions, verdict, intervalle: true, courbe: None });
    let zone = format!("entre {} et {}", nombre(-a, 6), nombre(a, 6));
    if definis == 0 {
        let cause = derniere.map(|e| format!(" {e}")).unwrap_or_default();
        return fini(etapes, vec![], format!("L’équation n’a de sens pour aucun nombre réel {zone}.{cause}"));
    }
    if presque == definis && definis > 10 {
        return fini(etapes, vec![], format!("Égalité vérifiée pour toutes les valeurs essayées {zone}."));
    }
    let mut r: Vec<f64> = vec![];
    for k in 0..pts.len() {
        let (t, Some(v)) = pts[k] else { continue };
        let voisin = |d: isize| k.checked_add_signed(d).and_then(|j| pts.get(j)).copied();
        if v == 0.0 {
            if [-1, 1].iter().all(|d| voisin(*d).is_none_or(|p| p.1 != Some(0.0))) {
                r.push(t);
            }
            continue;
        }
        for d in [-1isize, 1] {
            if let Some((mut hors, None)) = voisin(d) {
                let mut dans = t;
                for _ in 0..80 {
                    let m = (dans + hors) / 2.0;
                    if g(m).is_some() { dans = m } else { hors = m }
                }
                for bord in [hors, dans] {
                    if g(bord).is_some_and(|b| b.abs() < 1e-7 && b.abs() < 1e-4 * v.abs()) {
                        r.push(bord);
                        break;
                    }
                }
            }
        }
        let Some((t2, Some(v2))) = voisin(1) else { continue };
        if v2 != 0.0 && (v < 0.0) != (v2 < 0.0) {
            let (mut lo, mut hi) = (t, t2);
            let mut fm = Some(v);
            for _ in 0..80 {
                let m = (lo + hi) / 2.0;
                fm = g(m);
                match fm {
                    None => break,
                    Some(w) if w == 0.0 => {
                        (lo, hi) = (m, m);
                        break;
                    }
                    Some(w) if (w < 0.0) == (v < 0.0) => lo = m,
                    _ => hi = m,
                }
            }
            if fm.is_some_and(|w| w.abs() <= 1e-6 * v.abs().max(v2.abs())) {
                r.push((lo + hi) / 2.0);
            }
        } else if let Some((t0, Some(v0))) = voisin(-1) {
            if v.abs() <= v0.abs() && v.abs() <= v2.abs() && (v0 < 0.0) == (v < 0.0) && v0 != 0.0 && v2 != 0.0 && (v.abs() < v0.abs() || v.abs() < v2.abs()) {
                let (mut lo, mut hi) = (t0, t2);
                for _ in 0..90 {
                    let (p, q) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
                    let (Some(fp), Some(fq)) = (g(p), g(q)) else { break };
                    if fp.abs() < fq.abs() { hi = q } else { lo = p }
                }
                let m = (lo + hi) / 2.0;
                if g(m).is_some_and(|w| w.abs() < 1e-12 * v0.abs().max(v2.abs()).max(1e-3) || (w.abs() < 1e-14)) {
                    r.push(m);
                }
            }
        }
    }
    if env.budget == 0 {
        return Err("Cette équation demande trop de calculs.".into());
    }
    let sols: Vec<Val> = r
        .into_iter()
        .map(|v| if v.abs() < 1e-13 { 0.0 } else { v })
        .map(|v| reconnaitre(f, x, v, o).map_or(Val::approx(c(v, 0.0)), Val::exact))
        .collect();
    let mut uniques: Vec<Val> = vec![];
    for s in sols {
        if !uniques.iter().any(|u| (u.z.re - s.z.re).abs() < 1e-7 * s.z.re.abs().max(1.0)) {
            uniques.push(s);
        }
    }
    uniques.sort_by(|a, b| a.z.re.total_cmp(&b.z.re));
    let total = uniques.len();
    let mut verdict = match total {
        0 if nuls > 0 => format!("Les deux côtés sont égaux, à la précision du calcul, sur toute une partie de l’intervalle {zone}."),
        0 => format!("Aucune solution réelle trouvée {zone}."),
        1 => format!("Une solution réelle trouvée {zone}."),
        _ => format!("{total} solutions réelles trouvées {zone}."),
    };
    if total > AFFICHEES {
        uniques.sort_by(|a, b| a.z.re.abs().total_cmp(&b.z.re.abs()));
        uniques.truncate(AFFICHEES);
        uniques.sort_by(|a, b| a.z.re.total_cmp(&b.z.re));
        verdict += &format!(" Voici les {AFFICHEES} plus proches de 0.");
    }
    if o.complexes {
        etapes.push(Texte("Les solutions complexes ne sont cherchées que pour les polynômes.".into()));
    }
    fini(etapes, uniques, verdict)
}

fn tracer(f: &E, x: char, racines: &[&Val], o: &Reglages, limite: bool) -> Option<Courbe> {
    let (lo, hi) = racines.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v.z.re), b.max(v.z.re)));
    let centre = |a: f64, b: f64| ((a + b) / 2.0, (b - a) / 2.0);
    let (m, demi) = if racines.is_empty() {
        let sommet = polynome(f, x, &mut Env::new(o.deg, o.refs)).ok().flatten().filter(|p| p.len() == 3).map(|p| -p[1].z.re / (2.0 * p[2].z.re));
        (sommet.filter(|s| s.is_finite()).unwrap_or(0.0), if o.deg { 180.0 } else { 5.0 })
    } else if lo == hi {
        (lo, (lo.abs() * 0.5).clamp(1e-3, 1e12).max(if lo.abs() < 2.0 { 3.0 } else { 0.0 }))
    } else {
        let (m, d) = centre(lo, hi);
        (m, d * 1.75)
    };
    let mut bornes = [m - demi, m + demi];
    if bornes[0] > 0.0 && bornes[0] < demi {
        bornes[0] = -0.12 * bornes[1];
    } else if bornes[1] < 0.0 && -bornes[1] < demi {
        bornes[1] = -0.12 * bornes[0];
    }
    if limite {
        bornes = [bornes[0].max(-o.rayon), bornes[1].min(o.rayon)];
    }
    let mut env = Env::new(o.deg, o.refs);
    env.vars.push((x, c(0.0, 0.0)));
    let points = echantillon(f, x, bornes, &mut env);
    let marge = demi * 0.86;
    let mut ys: Vec<f64> = points.iter().flatten().filter(|p| (p[0] - m).abs() <= marge).map(|p| p[1]).collect();
    if ys.len() < 5 {
        return None;
    }
    ys.sort_by(f64::total_cmp);
    let (bas, haut) = (ys[ys.len() / 25].min(0.0), ys[ys.len() - 1 - ys.len() / 25].max(0.0));
    let h = if haut > bas { haut - bas } else { 2.0 };
    let mut pente = |r: f64| {
        let mut y = |t: f64| {
            env.vars[0].1 = c(t, 0.0);
            num(f, &mut env).map_or(0.0, |z| z.re)
        };
        y(r + demi * 0.01) >= y(r - demi * 0.01)
    };
    let racines = racines.iter().map(|v| (v.z.re, etiquette(v), pente(v.z.re))).collect();
    let y = [bas - h * 0.15, haut + h * 0.15];
    Some(Courbe { f: f.clone(), inconnue: x, depart: [bornes, y], nuage: vec![], points, x: bornes, y, racines })
}

fn etiquette(v: &Val) -> String {
    let (_, t, _) = v.ecrire(false);
    let mut t = crate::saisie::texte(&crate::saisie::lire(&t));
    if t.ends_with(')') && t.matches('(').count() == 1 {
        t = t.replace([')', '('], "");
    }
    if t.chars().count() <= 6 { t } else { crate::saisie::texte(&crate::saisie::lire(&complexe(v.z, 4))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saisie::lire;

    fn sol(t: &str, complexes: bool) -> String {
        sol_en(t, complexes, false, 10.0)
    }

    fn sol_en(t: &str, complexes: bool, deg: bool, rayon: f64) -> String {
        match resoudre(&lire(t), &Reglages { deg, complexes, rayon, refs: &[] }) {
            Ok(r) => r
                .solutions
                .iter()
                .map(|v| {
                    let (s, t, _) = v.ecrire(false);
                    format!("{s}{t}")
                })
                .collect::<Vec<_>>()
                .join(" ; "),
            Err(e) => format!("! {e}"),
        }
    }

    #[test]
    fn solutions() {
        let mut rates = vec![];
        for (t, complexes, attendu) in [
            ("2x\\p{2}−5x−3=0", false, "=−\\f{1}{2} ; =3"),
            ("3x+2=x−4", false, "=−3"),
            ("2x=3", false, "=\\f{3}{2}"),
            ("x\\p{2}=2", false, "=−\\r{2} ; =\\r{2}"),
            ("x\\p{2}−x−1=0", false, "=\\f{1 − \\r{5}}{2} ; =\\f{1 + \\r{5}}{2}"),
            ("x\\p{2}+x+1=0", false, ""),
            ("x\\p{2}+x+1=0", true, "=\\f{−1 − i\\r{3}}{2} ; =\\f{−1 + i\\r{3}}{2}"),
            ("z\\p{2}+4=0", true, "=−2i ; =2i"),
            ("x\\p{2}−6x+9=0", false, "=3"),
            ("x\\p{3}−6x\\p{2}+11x−6=0", false, "=1 ; =2 ; =3"),
            ("x\\p{3}=x", false, "=−1 ; =0 ; =1"),
            ("x\\p{3}=8", true, "=−1 − i\\r{3} ; =−1 + i\\r{3} ; =2"),
            ("x\\p{4}−5x\\p{2}+6=0", false, "=−\\r{3} ; =−\\r{2} ; =\\r{2} ; =\\r{3}"),
            ("x\\p{3}=2", false, "≈1,25992105"),
            ("x\\p{5}−x−1=0", false, "≈1,167303978"),
            ("x\\p{4}+1=0", false, ""),
            ("(x\\p{2}−2)\\p{2}=0", false, "=−\\r{2} ; =\\r{2}"),
            ("(x−1)\\p{4}=0", false, "=1"),
            ("x\\p{2}=ln(7)", false, "≈−1,394958834 ; ≈1,394958834"),
            ("x\\p{2}−10000000000x+1=0", false, "≈1 × 10\\p{−10} ; ≈10\u{202f}000\u{202f}000\u{202f}000"),
            ("cos(x)=\\f{1}{2}", false, "=−\\f{7π}{3} ; =−\\f{5π}{3} ; =−\\f{π}{3} ; =\\f{π}{3} ; =\\f{5π}{3} ; =\\f{7π}{3}"),
            ("cos(x)=x", false, "≈0,7390851332"),
            ("cos(x)=1", false, "=−2π ; =0 ; =2π"),
            ("ln(x)=2", false, "=e\\p{2}"),
            ("e\\p{x}=0", false, ""),
            ("e\\p{x}=1", false, "=0"),
            ("e\\p{x}=3", false, "≈1,098612289"),
            ("\\f{1}{x}=2", false, "=\\f{1}{2}"),
            ("\\f{1}{x}=0", false, ""),
            ("tan(x)=1÷2−x", false, "≈−8,9"),
            ("\\r{x}=3", false, "=9"),
            ("\\r{x−2}=0", false, "=2"),
            ("\\r{3x−1}=0", false, "=\\f{1}{3}"),
            ("abs(x)=3", false, "=−3 ; =3"),
            ("\\f{abs(x)}{x}=0", false, ""),
            ("\\f{x\\p{2}−1}{x−1}=0", false, "=−1"),
            ("x=x", false, ""),
            ("x=x+1", false, ""),
            ("\\i{0}{1}{x\\p{2}}=t", false, "=\\f{1}{3}"),
            ("2x", false, "=0"),
        ] {
            let r = sol(t, complexes);
            if r != attendu && !(attendu == "≈−8,9" && r.matches('≈').count() == 7) {
                rates.push(format!("{t} : {r} au lieu de {attendu}"));
            }
        }
        assert!(rates.is_empty(), "{}", rates.join("\n"));
        assert_eq!(sol_en("\\r{x}=5", false, false, 10.0), "");
        assert_eq!(sol_en("\\r{x}=5", false, false, 100.0), "=25");
        assert_eq!(sol_en("sin(x)=\\f{1}{2}", false, true, 100.0), "=30");
        assert!(sol_en("sin(x)=0", false, false, 1000.0).split(" ; ").count() == AFFICHEES);
        for t in ["x+y=1", "1=2", "x=1=2", "x+=2", "\\f{x}{0}=1", "="] {
            assert!(sol(t, false).starts_with('!'), "{t}");
        }
    }

    #[test]
    fn verdicts_et_courbe() {
        let o = Reglages { deg: false, complexes: false, rayon: 10.0, refs: &[] };
        let r = resoudre(&lire("cos\\p{2}(x)+sin\\p{2}(x)=1"), &o).unwrap_or_else(|e| panic!("{e}"));
        assert!(r.verdict.starts_with("Égalité vérifiée"), "{}", r.verdict);
        let r = resoudre(&lire("x=x"), &o).unwrap_or_else(|e| panic!("{e}"));
        assert!(r.verdict.starts_with("Toujours vrai"));
        let r = resoudre(&lire("2x\\p{2}−5x−3=0"), &o).unwrap_or_else(|e| panic!("{e}"));
        let k = r.courbe.unwrap_or_else(|| panic!("pas de courbe"));
        assert!(k.x[0] < -0.5 && k.x[1] > 3.0 && k.y[0] < -6.125 && k.y[1] > 0.0);
        assert_eq!(k.racines.len(), 2);
        let m: Vec<&str> = r.etapes.iter().filter_map(|e| if let Maths(m) = e { Some(m.as_str()) } else { None }).collect();
        assert_eq!(m, ["Δ = b\\p{2} − 4ac", "Δ = (−5)\\p{2} − 4 × 2 × (−3) = 49", "x = \\f{−b ± \\r{Δ}}{2a} = \\f{5 ± 7}{4}"]);
    }
}
