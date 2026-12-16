use crate::calcul::{bin, calculer, Env, Val, E, R};
use crate::equation::Courbe;
use crate::exact::{nombre, Rat, X};
use crate::matrice::{zero, Res};
use crate::saisie::{Item, Row};

pub struct Stats {
    pub lignes: Vec<(&'static str, &'static str, Val)>,
    pub boite: Option<[f64; 5]>,
    pub droite: Option<String>,
    pub courbe: Option<Courbe>,
}

pub fn ecrire(v: &Val) -> (&'static str, String) {
    match v.x.as_ref().and_then(X::as_rat).and_then(Rat::decimal).filter(|d| d.chars().count() <= 14) {
        Some(d) => ("=", d),
        None => ("≈", nombre(v.z.re, 7)),
    }
}

fn valeurs(r: &Row, refs: &[Res]) -> R<Vec<Val>> {
    let mut cases: Vec<&[Item]> = r.split(|it| *it == Item::C(';')).collect();
    if cases.last().is_some_and(|k| k.is_empty()) {
        cases.pop();
    }
    cases
        .into_iter()
        .enumerate()
        .map(|(k, t)| {
            let v = if t.is_empty() { Err("elle est vide.".into()) } else { calculer(&t.to_vec(), false, refs) };
            match v.map_err(|e| format!("Valeur n° {} : {e}", k + 1))? {
                Res::Nb(v) if v.z.im == 0.0 => Ok(v),
                _ => Err(format!("Valeur n° {} : il faut un nombre réel.", k + 1)),
            }
        })
        .collect()
}

fn entier(n: usize) -> Val {
    Val::exact(X::int(n as i128))
}

fn somme<'a>(v: impl Iterator<Item = &'a Val>) -> Val {
    v.fold(zero(), |s, v| s.add(v))
}

pub fn une(serie: &Row, effectifs: &Row, refs: &[Res]) -> R<Stats> {
    let x = valeurs(serie, refs)?;
    let mut n = valeurs(effectifs, refs).map_err(|e| format!("Effectifs, {}{}", e[..1].to_lowercase(), &e[1..]))?;
    if n.is_empty() {
        n = vec![entier(1); x.len()];
    }
    if n.len() != x.len() {
        return Err(format!("Il y a {} valeurs et {} effectifs : il en faut autant.", x.len(), n.len()));
    }
    if n.iter().any(|n| n.z.re < 0.0) {
        return Err("Un effectif ne peut pas être négatif.".into());
    }
    let mut s: Vec<(Val, Val)> = x.into_iter().zip(n).filter(|p| !p.1.nul()).collect();
    if s.is_empty() {
        return Err("Il faut au moins une valeur.".into());
    }
    s.sort_by(|a, b| a.0.z.re.total_cmp(&b.0.z.re));
    let total = somme(s.iter().map(|p| &p.1));
    let moyenne = somme(s.iter().map(|(x, n)| x.mul(n)).collect::<Vec<_>>().iter()).div(&total);
    let ecarts: Vec<Val> = s
        .iter()
        .map(|(x, n)| {
            let d = x.add(&moyenne.neg());
            d.mul(&d).mul(n)
        })
        .collect();
    let variance = somme(ecarts.iter()).div(&total);
    let rang = |part: f64, strict: bool| {
        let (seuil, mut cumul) = (part * total.z.re, 0.0);
        let marge = 1e-9 * total.z.re;
        for (x, n) in &s {
            cumul += n.z.re;
            if if strict { cumul > seuil + marge } else { cumul >= seuil - marge } {
                return x.clone();
            }
        }
        s[s.len() - 1].0.clone()
    };
    let mediane = rang(0.5, false).add(&rang(0.5, true)).div(&entier(2));
    let (q1, q3) = (rang(0.25, false), rang(0.75, false));
    let (min, max) = (s[0].0.clone(), s[s.len() - 1].0.clone());
    let boite = [&min, &q1, &mediane, &q3, &max].map(|v| v.z.re);
    let lignes = vec![
        ("Effectif total", "N", total),
        ("Moyenne", "\\o{x}", moyenne),
        ("Médiane", "Me", mediane),
        ("Premier quartile", "Q\\b{1}", q1.clone()),
        ("Troisième quartile", "Q\\b{3}", q3.clone()),
        ("Écart type", "σ", variance.rac()),
        ("Variance", "V", variance),
        ("Minimum", "", min.clone()),
        ("Maximum", "", max.clone()),
        ("Étendue", "", max.add(&min.neg())),
        ("Écart interquartile", "Q\\b{3} − Q\\b{1}", q3.add(&q1.neg())),
    ];
    Ok(Stats { lignes, boite: Some(boite), droite: None, courbe: None })
}

pub fn deux(a: &Row, b: &Row, refs: &[Res]) -> R<Stats> {
    let (x, y) = (valeurs(a, refs).map_err(|e| format!("Pour x : {e}"))?, valeurs(b, refs).map_err(|e| format!("Pour y : {e}"))?);
    if x.len() != y.len() {
        return Err(format!("Il y a {} valeurs de x et {} valeurs de y : il en faut autant.", x.len(), y.len()));
    }
    if x.len() < 2 {
        return Err("Il faut au moins deux points.".into());
    }
    let n = entier(x.len());
    let moyenne = |v: &[Val]| somme(v.iter()).div(&n);
    let (mx, my) = (moyenne(&x), moyenne(&y));
    let cov = |u: &[Val], mu: &Val, v: &[Val], mv: &Val| moyenne(&u.iter().zip(v).map(|(a, b)| a.add(&mu.neg()).mul(&b.add(&mv.neg()))).collect::<Vec<_>>());
    let (vx, vy, cxy) = (cov(&x, &mx, &x, &mx), cov(&y, &my, &y, &my), cov(&x, &mx, &y, &my));
    if vx.z.re <= 1e-24 * mx.z.re * mx.z.re {
        return Err("Tous les points ont le même x : il n’y a pas de droite y = ax + b.".into());
    }
    let pente = cxy.div(&vx);
    let origine = my.add(&pente.mul(&mx).neg());
    let mut lignes = vec![("Nombre de points", "N", n), ("Moyenne des x", "\\o{x}", mx), ("Moyenne des y", "\\o{y}", my), ("Pente", "a", pente.clone()), ("Ordonnée à l’origine", "b", origine.clone())];
    if !vy.nul() {
        lignes.push(("Corrélation", "r", cxy.div(&vx.mul(&vy).rac())));
    }
    lignes.push(("Covariance", "cov", cxy));
    let (sa, ta) = ecrire(&pente);
    let (sb, tb) = ecrire(&origine);
    let signe = if sa == "=" && sb == "=" { "=" } else { "≈" };
    let ax = match ta.as_str() {
        "0" => String::new(),
        "1" => "x".into(),
        "−1" => "−x".into(),
        _ => format!("{ta}x"),
    };
    let suite = match (ax.is_empty(), tb.strip_prefix('−')) {
        (true, _) => tb.clone(),
        _ if tb == "0" => String::new(),
        (_, Some(t)) => format!(" − {t}"),
        _ => format!(" + {tb}"),
    };
    let points: Vec<[f64; 2]> = x.iter().zip(&y).map(|(a, b)| [a.z.re, b.z.re]).collect();
    let bornes = |k: usize| {
        let (lo, hi) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let e = if hi > lo { hi - lo } else { lo.abs().max(1.0) };
        let (a, b) = (lo - e * if k == 0 { 0.26 } else { 0.14 }, hi + e * 0.14);
        if a > 0.0 && lo < e { [-e * 0.1, b] } else if b < 0.0 && -hi < e { [a, e * 0.1] } else { [a, b] }
    };
    let f = bin('+', bin('×', E::V(Box::new(pente)), E::Var('x')), E::V(Box::new(origine)));
    let courbe = Courbe::nouvelle(f, 'x', bornes(0), bornes(1), vec![], points.clone(), &mut Env::new(false, &[]));
    Ok(Stats { lignes, boite: None, droite: Some(format!("y {signe} {ax}{suite}")), courbe: Some(courbe) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saisie::lire;

    fn lignes(s: R<Stats>) -> String {
        s.map_or_else(|e| format!("! {e}"), |s| s.lignes.iter().map(|(_, n, v)| format!("{n}{}{}", ecrire(v).0, ecrire(v).1)).collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn une_variable() {
        let r = |x: &str, n: &str| lignes(une(&lire(x), &lire(n), &[]));
        assert_eq!(r("12;15;9;14;11;15", ""), "N=6 \\o{x}≈12,66667 Me=13 Q\\b{1}=11 Q\\b{3}=15 σ≈2,211083 V≈4,888889 =9 =15 =6 Q\\b{3} − Q\\b{1}=4");
        assert_eq!(r("3;1;2", "1;2;1"), "N=4 \\o{x}=1,75 Me=1,5 Q\\b{1}=1 Q\\b{3}=2 σ≈0,8291562 V=0,6875 =1 =3 =2 Q\\b{3} − Q\\b{1}=1");
        assert_eq!(r("2,5;", ""), "N=1 \\o{x}=2,5 Me=2,5 Q\\b{1}=2,5 Q\\b{3}=2,5 σ=0 V=0 =2,5 =2,5 =0 Q\\b{3} − Q\\b{1}=0");
        for (x, n) in [("", ""), ("1;2", "1"), ("1;;2", ""), ("1;2", "1;−1"), ("1;2", "0;0"), ("1;2i", ""), ("1;x", ""), ("1", "é")] {
            assert!(r(x, n).starts_with('!'), "{x} / {n}");
        }
    }

    #[test]
    fn deux_variables() {
        let s = deux(&lire("1;2;3;4"), &lire("2;4;5;4"), &[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(s.droite.as_deref(), Some("y = 0,7x + 2"));
        assert_eq!(lignes(Ok(s)), "N=4 \\o{x}=2,5 \\o{y}=3,75 a=0,7 b=2 r≈0,7181848 cov=0,875");
        let droite = |x: &str, y: &str| deux(&lire(x), &lire(y), &[]).map(|s| s.droite.unwrap_or_default());
        assert_eq!(droite("0;1", "0;−1"), Ok("y = −x".into()));
        assert_eq!(droite("0;1;2", "3;3;3"), Ok("y = 3".into()));
        assert_eq!(droite("2020;2021;2022", "1;2;3"), Ok("y = x − 2019".into()));
        for (x, y) in [("1;1", "2;3"), ("1", "1"), ("1;2", "1"), ("", "")] {
            assert!(droite(x, y).is_err(), "{x} / {y}");
        }
    }
}
