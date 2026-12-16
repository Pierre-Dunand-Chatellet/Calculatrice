use crate::calcul::{bin, evaluer, polynome, Env, Val, DIV0, E, R};
use crate::equation::{combinaison, ecrire_polynome, ecrire_val, separer, une_inconnue, Etape, Reglages, Resolution};
use crate::exact::{nombre, Rat};
use crate::matrice::{choisir_pivot, eliminer, reduire_lignes, un, zero};
use crate::saisie::{lire, texte, Row};
use Etape::{Maths, Texte};

pub const MAX: usize = 6;

pub fn resoudre(lignes: &[&Row], o: &Reglages) -> R<Resolution> {
    let f: Vec<E> = lignes
        .iter()
        .enumerate()
        .map(|(k, r)| separer(r).map(|s| s.0).map_err(|e| format!("Équation {} : {e}", k + 1)))
        .collect::<R<_>>()?;
    let mut lettres = vec![];
    f.iter().for_each(|e| e.libres(&mut lettres));
    lettres.sort();
    lettres.dedup();
    if lettres.is_empty() {
        return Err("Il n’y a pas d’inconnue : ajoutez des lettres, par exemple x et y.".into());
    }
    if lettres.len() > MAX {
        return Err(format!("Ce système a {} inconnues : le maximum est {MAX}.", lettres.len()));
    }
    let mut env = Env::new(o.deg, o.refs);
    let lineaire: Option<Vec<Vec<Val>>> = f.iter().map(|e| affine(e, &lettres, &mut env)).collect::<R<_>>()?;
    match lineaire {
        Some(t) => Ok(gauss(t, &lettres, lignes)),
        None if lettres.len() == 2 && f.len() == 2 => substitution(&f, [lettres[0], lettres[1]], o),
        None => Err("Ce système n’est pas linéaire : il se résout ici seulement avec deux équations et deux inconnues.".into()),
    }
}

fn constante(e: &E) -> bool {
    let mut v = vec![];
    e.libres(&mut v);
    v.is_empty()
}

fn isoler(e: &E, y: char, env: &mut Env) -> R<Option<(Val, E)>> {
    if !e.depend(y) {
        return Ok(Some((zero(), e.clone())));
    }
    Ok(match e {
        E::Var(_) => Some((un(), E::Nb(Rat::int(0)))),
        E::Neg(a) => isoler(a, y, env)?.map(|(k, r)| (k.neg(), E::Neg(Box::new(r)))),
        E::Bin(op @ ('+' | '−'), a, b) => match (isoler(a, y, env)?, isoler(b, y, env)?) {
            (Some((k, r)), Some((l, s))) => Some((k.add(&if *op == '+' { l } else { l.neg() }), bin(*op, r, s))),
            _ => None,
        },
        E::Bin('×', a, b) if constante(a) || constante(b) => {
            let (k, e) = if constante(a) { (a, b) } else { (b, a) };
            let v = evaluer(k, env)?;
            isoler(e, y, env)?.map(|(l, r)| (v.mul(&l), bin('×', (**k).clone(), r)))
        }
        E::Bin('÷', a, b) if constante(b) => {
            let d = evaluer(b, env)?;
            if d.nul() {
                return Err(DIV0.into());
            }
            isoler(a, y, env)?.map(|(k, r)| (k.div(&d), bin('÷', r, (**b).clone())))
        }
        _ => None,
    })
}

fn affine(f: &E, lettres: &[char], env: &mut Env) -> R<Option<Vec<Val>>> {
    let (mut e, mut ligne) = (f.clone(), vec![]);
    for y in lettres {
        let Some((k, reste)) = isoler(&e, *y, env)? else { return Ok(None) };
        ligne.push(k);
        e = reste;
    }
    ligne.push(evaluer(&e, env)?.neg());
    Ok(Some(ligne))
}

fn ecrire_systeme(t: &[Vec<Val>], lettres: &[char]) -> String {
    let n = lettres.len();
    let lignes: String = t
        .iter()
        .map(|l| format!("{{{} = {}}}", combinaison(l[..n].iter().zip(lettres.iter().map(char::to_string))), ecrire_val(&l[n])))
        .collect();
    format!("\\y{}{lignes}", t.len())
}

fn liste(v: &[char]) -> String {
    let v: Vec<String> = v.iter().map(char::to_string).collect();
    match v.split_last() {
        Some((d, reste)) if !reste.is_empty() => format!("{} et {d}", reste.join(", ")),
        _ => v.concat(),
    }
}

fn gauss(mut t: Vec<Vec<Val>>, lettres: &[char], lignes: &[&Row]) -> Resolution {
    let n = lettres.len();
    let mut etapes = vec![];
    let serre = |t: String| t.replace([' ', '\u{202f}'], "");
    let depart = ecrire_systeme(&t, lettres);
    let saisi = lignes.iter().map(|r| texte(r)).collect::<Vec<_>>().join(" ; ");
    if serre(texte(&lire(&depart))) != serre(saisi) {
        etapes.push(Texte("On range les inconnues à gauche et les nombres à droite.".into()));
        etapes.push(Maths(depart));
    }
    let mut r = 0;
    for col in 0..n {
        let Some(p) = choisir_pivot(&t, r, col) else { continue };
        let mut ops = vec![];
        if p != r {
            ops.push(format!("L\\b{{{}}} ↔ L\\b{{{}}}", r + 1, p + 1));
            t.swap(p, r);
        }
        for i in r + 1..t.len() {
            if t[i][col].nul() {
                continue;
            }
            let k = eliminer(&mut t, r, i, col).neg();
            let ajout = combinaison([(&un(), format!("L\\b{{{}}}", i + 1)), (&k, format!("L\\b{{{}}}", r + 1))].into_iter());
            ops.push(format!("L\\b{{{}}} ← {ajout}", i + 1));
        }
        if !ops.is_empty() {
            etapes.push(Texte(format!("On élimine {} dans les lignes sous L{}.", lettres[col], r + 1)));
            etapes.extend(ops.into_iter().map(Maths));
            etapes.push(Maths(ecrire_systeme(&t, lettres)));
        }
        r += 1;
    }
    let mut res = Resolution { inconnue: lettres[0], noms: vec![], etapes, solutions: vec![], verdict: String::new(), intervalle: false, courbe: None };
    if let Some(l) = t.iter().find(|l| l[..n].iter().all(Val::nul) && !l[n].nul()) {
        res.verdict = format!("Aucune solution : on arrive à 0 = {}, ce qui est impossible.", texte(&lire(&ecrire_val(&l[n]))));
        return res;
    }
    let (pivots, _) = reduire_lignes(&mut t, n);
    let libres: Vec<usize> = (0..n).filter(|k| !pivots.contains(k)).collect();
    if libres.is_empty() {
        if n > 1 {
            res.etapes.push(Texte("On remonte : la dernière ligne donne une inconnue, puis on remplace dans les autres.".into()));
        }
        res.solutions = t[..n].iter().map(|l| l[n].clone()).collect();
        res.noms = lettres.iter().map(char::to_string).collect();
        res.verdict = "Une seule solution.".into();
        return res;
    }
    let noms: Vec<char> = libres.iter().map(|&k| lettres[k]).collect();
    res.etapes.push(Texte(format!("Il reste moins d’équations utiles que d’inconnues : on exprime tout en fonction de {}.", liste(&noms))));
    for (l, &p) in t.iter().zip(&pivots) {
        let moins: Vec<Val> = libres.iter().map(|&k| l[k].neg()).collect();
        let termes = std::iter::once((&l[n], String::new())).chain(moins.iter().zip(noms.iter().map(char::to_string)));
        res.etapes.push(Maths(format!("{} = {}", lettres[p], combinaison(termes))));
    }
    res.verdict = format!("Une infinité de solutions : {} {} prendre n’importe quelle valeur.", liste(&noms), if noms.len() > 1 { "peuvent" } else { "peut" });
    res
}

fn substitution(f: &[E], lettres: [char; 2], o: &Reglages) -> R<Resolution> {
    if f.iter().any(E::lourde) {
        return Err("Un système avec une intégrale, une somme ou une dérivée n’est résolu que s’il est linéaire.".into());
    }
    let mut env = Env::new(o.deg, o.refs);
    let mut choix = None;
    for (y, x) in [(lettres[1], lettres[0]), (lettres[0], lettres[1])] {
        for k in 0..2 {
            if choix.is_none() {
                choix = isoler(&f[k], y, &mut env)?.filter(|(a, _)| !a.nul()).map(|(a, r)| (k, x, y, a, r));
            }
        }
    }
    let Some((k, x, y, a, reste)) = choix else {
        return Err("Aucune des deux inconnues ne s’isole directement : ce système n’est pas résolu ici.".into());
    };
    let expr = bin('÷', E::Neg(Box::new(reste)), E::V(Box::new(a)));
    let g = f[1 - k].remplacer(y, &expr);
    if !g.depend(x) {
        return Err(format!("{x} disparaît quand on remplace {y} : ce système n’est pas résolu ici."));
    }
    let rang = |k: usize| if k == 0 { "première" } else { "deuxième" };
    let mut etapes = vec![Texte(format!("On isole {y} dans la {} équation.", rang(k)))];
    if let Some(p) = polynome(&expr, x, &mut env)? {
        etapes.push(Maths(format!("{y} = {}", ecrire_polynome(&p, x))));
    }
    etapes.push(Texte(format!("On remplace {y} dans la {} équation : il ne reste que {x}.", rang(1 - k))));
    if let Some(p) = polynome(&g, x, &mut env)?.filter(|p| p.len() > 1) {
        etapes.push(Maths(format!("{} = 0", ecrire_polynome(&p, x))));
    }
    let mut res = une_inconnue(&g, x, true, o)?;
    etapes.append(&mut res.etapes);
    if res.solutions.is_empty() {
        return Ok(Resolution { etapes, ..res });
    }
    let mut couples = vec![];
    for s in std::mem::take(&mut res.solutions) {
        let mut env = Env::new(o.deg, o.refs);
        env.vars.push((x, s.z));
        env.vx.extend(s.x.clone().map(|e| (x, e)));
        if let Some(v) = evaluer(&expr, &mut env).ok().filter(|v| o.complexes || v.z.im == 0.0) {
            couples.push(if x == lettres[0] { [s, v] } else { [v, s] });
        }
    }
    couples.sort_by(|a, b| a[0].z.re.total_cmp(&b[0].z.re).then(a[1].z.re.total_cmp(&b[1].z.re)));
    let total = couples.len();
    let mut verdict = match total {
        0 => "Aucun couple solution".to_string(),
        1 => "Un seul couple solution".into(),
        _ => format!("{total} couples solutions"),
    };
    if res.intervalle {
        let b = nombre(o.rayon, 6);
        verdict += &format!(", en cherchant {x} entre −{b} et {b}");
    }
    verdict.push('.');
    if let Some(p) = res.verdict.find(" Choisissez").or(res.verdict.find(" Voici")) {
        verdict += &res.verdict[p..];
    }
    let noms = (0..total).flat_map(|k| lettres.map(|l| if total > 1 { format!("{l}\\b{{{}}}", k + 1) } else { l.to_string() })).collect();
    Ok(Resolution { noms, etapes, solutions: couples.into_iter().flatten().collect(), verdict, ..res })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sol(t: &[&str], complexes: bool) -> (String, String) {
        let r: Vec<Row> = t.iter().map(|t| lire(t)).collect();
        match resoudre(&r.iter().collect::<Vec<_>>(), &Reglages { deg: false, complexes, rayon: 10.0, refs: &[] }) {
            Ok(r) => {
                assert_eq!(r.noms.len(), r.solutions.len());
                let s = r.noms.iter().zip(&r.solutions).map(|(n, v)| format!("{n}{}{}", v.ecrire(false).0, v.ecrire(false).1)).collect::<Vec<_>>().join(" ; ");
                (s, r.verdict)
            }
            Err(e) => (format!("! {e}"), String::new()),
        }
    }

    #[test]
    fn systemes() {
        for (t, attendu) in [
            (&["x+y=5", "x−y=1"][..], "x=3 ; y=2"),
            (&["2x+3y=7", "4x−y=1"], "x=\\f{5}{7} ; y=\\f{13}{7}"),
            (&["x+y+z=6", "2y+5z=−4", "2x+5y−z=27"], "x=5 ; y=3 ; z=−2"),
            (&["y=2x+1", "y=x"], "x=−1 ; y=−1"),
            (&["2(x+y)=3", "\\f{x−y}{2}=1"], "x=\\f{7}{4} ; y=−\\f{1}{4}"),
            (&["x=2", "x+y=3", "2x+2y=6"], "x=2 ; y=1"),
            (&["\\r{2}x+y=0", "x−\\r{2}y=3"], "x=1 ; y=−\\r{2}"),
            (&["ln(2)x+y=1", "y=0"], "x≈1,442695041 ; y=0"),
            (&["x+y=5", "xy=6"], "x\\b{1}=2 ; y\\b{1}=3 ; x\\b{2}=3 ; y\\b{2}=2"),
            (&["x\\p{2}+y\\p{2}=25", "x+y=7"], "x\\b{1}=3 ; y\\b{1}=4 ; x\\b{2}=4 ; y\\b{2}=3"),
            (&["y=x\\p{2}", "y=2x−1"], "x=1 ; y=1"),
            (&["\\f{x}{y}=2", "x+y=9"], "x=6 ; y=3"),
            (&["y=e\\p{x}", "y=1"], "x=0 ; y=1"),
            (&["x\\p{2}+y=1", "x=3"], "x=3 ; y=−8"),
        ] {
            let (s, v) = sol(t, false);
            assert_eq!(s, attendu, "{t:?}");
            assert!(v.starts_with("Un") || v.starts_with("2 couples"), "{v}");
        }
        for (t, attendu) in [
            (&["x+y=1", "x+y=2"][..], "Aucune solution : on arrive à 0 = 1, ce qui est impossible."),
            (&["x+y=1", "2x+2y=2"], "Une infinité de solutions : y peut prendre n’importe quelle valeur."),
            (&["x+y+z=1", "x−y=0"], "Une infinité de solutions : z peut prendre n’importe quelle valeur."),
            (&["x+y+z=1", "2x+2y+2z=2"], "Une infinité de solutions : y et z peuvent prendre n’importe quelle valeur."),
            (&["y=x\\p{2}+1", "y=0"], "Aucune solution réelle. Choisissez « complexes » pour voir les 2 autres."),
        ] {
            let (s, v) = sol(t, false);
            assert_eq!((s.as_str(), v.as_str()), ("", attendu), "{t:?}");
        }
        assert_eq!(sol(&["y=x\\p{2}+1", "y=0"], true).0, "x\\b{1}=−i ; y\\b{1}=0 ; x\\b{2}=i ; y\\b{2}=0");
        for t in [&["x\\p{2}+y\\p{2}=25", "x\\p{2}−y\\p{2}=7"][..], &["1=1", "2=2"], &["x\\p{2}+y+z=1", "x=1", "y=2"], &["x+=1", "x=2"], &["a+b+c+d+f+g+h=1", "a=1"]] {
            assert!(sol(t, false).0.starts_with('!'), "{t:?}");
        }
    }

    #[test]
    fn etapes_du_pivot() {
        let r = [lire("2x+3y=7"), lire("4x−y=1")];
        let s = resoudre(&[&r[0], &r[1]], &Reglages { deg: false, complexes: false, rayon: 10.0, refs: &[] }).unwrap_or_else(|e| panic!("{e}"));
        let m: Vec<&str> = s.etapes.iter().filter_map(|e| if let Maths(m) = e { Some(m.as_str()) } else { None }).collect();
        assert_eq!(m, ["L\\b{2} ← L\\b{2} − 2L\\b{1}", "\\y2{2x + 3y = 7}{−7y = −13}"]);
    }
}
