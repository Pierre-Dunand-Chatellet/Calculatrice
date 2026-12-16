use crate::saisie::{lire, nom_en, Chemin, Curseur, Item, Row, Sorte};
use eframe::egui::{pos2, vec2, Color32, FontFamily, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::sync::Arc;

pub struct Arret {
    pub curseur: Curseur,
    pub x: f32,
    pub haut: f32,
    pub bas: f32,
}

enum Dessin {
    Texte(Pos2, Arc<Galley>),
    Trait(Vec<Pos2>, f32),
    Vide(Rect),
}

#[derive(Default)]
pub struct Boite {
    pub l: f32,
    pub h: f32,
    pub b: f32,
    dessins: Vec<Dessin>,
    pub arrets: Vec<Arret>,
}

pub fn romain() -> FontFamily {
    FontFamily::Name("romain".into())
}
pub fn italique() -> FontFamily {
    FontFamily::Name("italique".into())
}

const OPERATEURS: &str = "+−×÷=±≈";
const VIDE: Color32 = Color32::from_rgb(0x8B, 0x90, 0xA3);

impl Boite {
    fn poser(&mut self, o: Boite, dx: f32, dy: f32) {
        let d = vec2(dx, dy);
        self.h = self.h.max(o.h - dy);
        self.b = self.b.max(o.b + dy);
        self.dessins.extend(o.dessins.into_iter().map(|k| match k {
            Dessin::Texte(p, g) => Dessin::Texte(p + d, g),
            Dessin::Trait(v, e) => Dessin::Trait(v.into_iter().map(|p| p + d).collect(), e),
            Dessin::Vide(r) => Dessin::Vide(r.translate(d)),
        }));
        self.arrets.extend(o.arrets.into_iter().map(|a| Arret { x: a.x + dx, haut: a.haut + dy, bas: a.bas + dy, ..a }));
    }

    fn ajouter(&mut self, o: Boite) {
        let (dx, l) = (self.l, o.l);
        self.poser(o, dx, 0.0);
        self.l += l;
    }

    pub fn taille(&self) -> Vec2 {
        vec2(self.l, self.h + self.b)
    }

    pub fn peindre(&self, p: &Painter, base: Pos2, couleur: Color32) {
        let d = base.to_vec2();
        for k in &self.dessins {
            match k {
                Dessin::Texte(q, g) => p.galley_with_override_text_color(*q + d, g.clone(), couleur),
                Dessin::Trait(v, e) => {
                    p.add(Shape::line(v.iter().map(|q| *q + d).collect(), Stroke::new(*e, couleur)));
                }
                Dessin::Vide(r) => {
                    p.rect_stroke(r.translate(d), 2.0, Stroke::new(1.2, VIDE), StrokeKind::Inside);
                }
            }
        }
    }

    pub fn arret(&self, c: &Curseur) -> Option<&Arret> {
        self.arrets.iter().find(|a| a.curseur == *c)
    }

    pub fn plus_proche(&self, p: Vec2) -> Option<&Arret> {
        let ecart = |a: &&Arret| {
            let dy = if p.y < a.haut { a.haut - p.y } else { (p.y - a.bas).max(0.0) };
            (a.x - p.x).abs() + 2.0 * dy + (a.bas - a.haut) * 0.01
        };
        self.arrets.iter().min_by(|a, b| ecart(a).total_cmp(&ecart(b)))
    }
}

fn glyphe(p: &Painter, ch: char, taille: f32, famille: FontFamily) -> Boite {
    let g = p.layout_no_wrap(ch.to_string(), FontId::new(taille, famille), Color32::PLACEHOLDER);
    let base = g.rows.first().and_then(|r| Some(r.pos.y + r.row.glyphs.first()?.pos.y)).unwrap_or(0.0);
    let b = if "gjpqyQ(),√=Σ∫".contains(ch) { 0.2 } else { 0.05 };
    Boite { l: g.size().x, h: taille * 0.72, b: taille * b, dessins: vec![Dessin::Texte(pos2(0.0, -base), g)], arrets: vec![] }
}

fn fixe(p: &Painter, t: &str, taille: f32) -> Boite {
    let mut b = rangee(p, &lire(t), taille, &vec![]);
    b.arrets.clear();
    b
}

fn parenthese(p: &Painter, ch: char, taille: f32, h: f32, b: f32) -> Boite {
    let k = ((h + b) / (taille * 0.92)).max(1.0);
    if k < 1.15 {
        return glyphe(p, ch, taille, romain());
    }
    let g = glyphe(p, ch, taille * k, romain());
    let mut r = Boite { l: g.l, ..Default::default() };
    let dy = (b - h) / 2.0 + taille * k * 0.26;
    r.poser(g, 0.0, dy);
    (r.h, r.b) = (h, b);
    r
}

fn groupe(p: &Painter, dedans: Boite, taille: f32) -> Boite {
    let (h, b) = (dedans.h, dedans.b);
    let mut r = Boite::default();
    r.ajouter(parenthese(p, '(', taille, h, b));
    r.ajouter(dedans);
    r.ajouter(parenthese(p, ')', taille, h, b));
    r
}

fn ouvrante(r: &Row, fin: usize) -> usize {
    let mut n = 0;
    (0..=fin)
        .rev()
        .find(|&j| {
            n += match r[j] {
                Item::C(')') => 1,
                Item::C('(') => -1,
                _ => 0,
            };
            n == 0
        })
        .unwrap_or(fin)
}

fn courbe_paren(h: f32, l: f32, miroir: bool) -> Vec<Pos2> {
    (0..=24)
        .map(|k| {
            let s = k as f32 / 12.0 - 1.0;
            let x = l * s * s;
            pos2(if miroir { l - x } else { x }, h * k as f32 / 24.0)
        })
        .collect()
}

pub fn accolade(h: f32, l: f32) -> Vec<Pos2> {
    let (m, r) = (l / 2.0, (h * 0.12).min(l));
    let quart = |x0: f32, y0: f32, x1: f32, y1: f32, fin: bool| {
        (0..=8).map(move |k| {
            let a = k as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
            let (u, v) = if fin { (1.0 - a.cos(), a.sin()) } else { (a.sin(), 1.0 - a.cos()) };
            pos2(x0 + (x1 - x0) * u, y0 + (y1 - y0) * v)
        })
    };
    let haut: Vec<Pos2> = quart(l, 0.0, m, r, false).chain(quart(m, h / 2.0 - r, 0.0, h / 2.0, true)).collect();
    let bas: Vec<Pos2> = haut.iter().rev().map(|q| pos2(q.x, h - q.y)).collect();
    haut.into_iter().chain(bas).collect()
}

fn grille(s: &mut Boite, cases: Vec<Boite>, colonnes: usize, t: f32, centre: bool) {
    let (jeu_x, jeu_y) = (t * 0.75, t * 0.34);
    let larges: Vec<f32> = (0..colonnes).map(|j| cases.iter().skip(j).step_by(colonnes).map(|b| b.l).fold(0.0, f32::max)).collect();
    let hauts: Vec<(f32, f32)> = cases.chunks(colonnes).map(|l| l.iter().fold((t * 0.72, t * 0.1), |m, b| (m.0.max(b.h), m.1.max(b.b)))).collect();
    let total = hauts.iter().map(|h| h.0 + h.1).sum::<f32>() + jeu_y * (hauts.len() - 1) as f32;
    let (x0, mut y) = (s.l, -t * 0.26 - total / 2.0);
    let mut it = cases.into_iter();
    for (h, b) in hauts {
        let mut x = x0;
        for l in &larges {
            let Some(k) = it.next() else { break };
            let dx = if centre { (l - k.l) / 2.0 } else { 0.0 };
            s.poser(k, x + dx, y + h);
            x += l + jeu_x;
        }
        y += h + b + jeu_y;
    }
    s.l = x0 + larges.iter().sum::<f32>() + jeu_x * (colonnes - 1) as f32;
}

pub fn liste(p: &Painter, r: &Row, t: f32, largeur: f32) -> Boite {
    let mut s = Boite::default();
    let (mut x, mut y, mut debut) = (0.0f32, 0.0f32, 0);
    let mut morceaux = vec![];
    while debut <= r.len() {
        let fin = (debut..r.len()).find(|&k| r[k] == Item::C(';')).map_or(r.len(), |k| k + 1);
        let mut b = rangee(p, &r[debut..fin].to_vec(), t, &vec![]);
        for a in &mut b.arrets {
            match a.curseur.chemin.first_mut() {
                Some(c) => c.0 += debut,
                None => a.curseur.pos += debut,
            }
        }
        if fin < r.len() || r.last() == Some(&Item::C(';')) {
            b.arrets.retain(|a| !a.curseur.chemin.is_empty() || a.curseur.pos < fin);
        }
        morceaux.push(b);
        if fin == r.len() && r.last() != Some(&Item::C(';')) || debut == r.len() {
            break;
        }
        debut = fin;
    }
    let interligne = morceaux.iter().map(|b| b.h + b.b + t * 0.3).fold(t * 1.5, f32::max);
    for b in morceaux {
        if x > 0.0 && x + b.l > largeur {
            (x, y) = (0.0, y + interligne);
        }
        let l = b.l;
        s.poser(b, x, y);
        x += l;
        s.l = s.l.max(x);
    }
    s
}

pub fn rangee(p: &Painter, r: &Row, t: f32, chemin: &Chemin) -> Boite {
    let mut s = Boite { h: t * 0.72, b: t * 0.05, ..Default::default() };
    let arret = |s: &mut Boite, pos: usize| {
        let a = Arret { curseur: Curseur { chemin: chemin.clone(), pos }, x: s.l, haut: -t * 0.82, bas: t * 0.26 };
        s.arrets.push(a);
    };
    if r.is_empty() {
        arret(&mut s, 0);
        if !chemin.is_empty() {
            s.dessins.push(Dessin::Vide(Rect::from_min_max(pos2(0.0, -t * 0.66), pos2(t * 0.5, t * 0.06))));
            s.l = t * 0.5;
            s.arrets[0].x = t * 0.25;
        }
        return s;
    }

    let car = |k: usize| if let Some(Item::C(c)) = r.get(k) { Some(*c) } else { None };
    let operateur = |k: usize| car(k).is_some_and(|c| OPERATEURS.contains(c));
    let avant = |k: usize| (0..k).rev().find(|j| car(*j) != Some(' '));

    let mut blocs: Vec<Option<Boite>> = Vec::with_capacity(r.len());
    for (i, it) in r.iter().enumerate() {
        blocs.push(match it {
            Item::C(_) => None,
            Item::B(sorte, k) => {
                let hauteur = avant(i).map_or(t * 0.72, |j| {
                    let debut = if car(j) == Some(')') { ouvrante(r, j) } else { j };
                    blocs[debut..=j].iter().flatten().map(|b| b.h).fold(t * 0.72, f32::max)
                });
                Some(bloc(p, *sorte, k, t, chemin, i, hauteur))
            }
        });
    }

    let mut etendue: Vec<Option<(f32, f32)>> = vec![None; r.len()];
    let mut pile: Vec<(usize, f32, f32)> = vec![];
    for i in 0..r.len() {
        match car(i) {
            Some('(') => pile.push((i, t * 0.72, t * 0.2)),
            Some(')') => {
                if let Some((j, h, b)) = pile.pop() {
                    etendue[i] = Some((h, b));
                    etendue[j] = Some((h, b));
                    if let Some(x) = pile.last_mut() {
                        (x.1, x.2) = (x.1.max(h), x.2.max(b));
                    }
                }
            }
            _ => {
                if let (Some(x), Some(b)) = (pile.last_mut(), &blocs[i]) {
                    (x.1, x.2) = (x.1.max(b.h), x.2.max(b.b));
                }
            }
        }
    }
    for (i, h, b) in pile {
        etendue[i] = Some((h, b));
    }

    let mut fin_nom = 0;
    for i in 0..r.len() {
        if i >= fin_nom {
            if let Some(nom) = nom_en(r, i) {
                fin_nom = i + nom.chars().count();
                if nom == "r" {
                    while car(fin_nom).is_some_and(|c| c.is_ascii_digit()) {
                        fin_nom += 1;
                    }
                }
                if i > 0 && car(i - 1).is_none_or(|c| c.is_alphanumeric() || c == ')') {
                    s.l += t * 0.14;
                }
            }
        }
        arret(&mut s, i);
        if let Some(b) = blocs[i].take() {
            s.ajouter(b);
            continue;
        }
        let Some(ch) = car(i) else { continue };
        match ch {
            ' ' => {
                let colle = operateur(i + 1) || (i > 0 && operateur(i - 1));
                s.l += if colle { 0.0 } else { t * 0.25 };
            }
            '\u{202f}' => s.l += t * 0.16,
            ';' => {
                s.l += t * 0.16;
                s.ajouter(glyphe(p, ch, t, romain()));
                s.l += t * 0.34;
            }
            '(' | ')' => {
                let (h, b) = etendue[i].unwrap_or((0.0, 0.0));
                s.ajouter(parenthese(p, ch, t, h, b));
            }
            _ if OPERATEURS.contains(ch) => {
                let binaire = !"+−±".contains(ch) || avant(i).is_some_and(|j| !operateur(j) && car(j) != Some('('));
                let marge = if binaire { t * 0.2 } else { 0.0 };
                s.l += marge;
                s.ajouter(glyphe(p, ch, t, romain()));
                s.l += if ch == '±' { t * 0.2 } else { marge };
            }
            _ => {
                let nom = i < fin_nom;
                let famille = if ch.is_ascii_alphabetic() && !nom { italique() } else { romain() };
                s.ajouter(glyphe(p, ch, t, famille));
                if nom && i + 1 == fin_nom && ch.is_alphabetic() && car(i + 1) != Some('(') && !matches!(r.get(i + 1), Some(Item::B(Sorte::Exp, _))) {
                    s.l += t * 0.14;
                }
            }
        }
    }
    arret(&mut s, r.len());
    s
}

fn bloc(p: &Painter, sorte: Sorte, k: &[Row], t: f32, chemin: &Chemin, i: usize, avant: f32) -> Boite {
    let case = |n: usize, t: f32| {
        let mut c = chemin.clone();
        c.push((i, n));
        rangee(p, &k[n], t, &c)
    };
    let petit = (t * 0.66).max(9.0);
    let trait_ = (t * 0.052).max(1.0);
    let mut s = Boite::default();
    match sorte {
        Sorte::Frac => {
            let dedans = if chemin.is_empty() { t * 0.96 } else { (t * 0.82).max(9.0) };
            fraction(&mut s, case(0, dedans), case(1, dedans), t);
        }
        Sorte::Exp => {
            let e = case(0, petit);
            let dy = -(avant - t * 0.3).max(t * 0.36) - (e.b - petit * 0.2).max(0.0);
            s.l = e.l + t * 0.04;
            s.poser(e, t * 0.04, dy);
        }
        Sorte::Ind => {
            let e = case(0, petit);
            s.l = e.l + t * 0.04;
            s.poser(e, t * 0.02, t * 0.2);
        }
        Sorte::Bar => {
            let d = case(0, t);
            let (l, h) = (d.l, d.h.min(t * 0.5) + t * 0.14);
            s.ajouter(d);
            s.dessins.push(Dessin::Trait(vec![pos2(l * 0.1, -h), pos2(l, -h)], trait_));
        }
        Sorte::Mat(_, c) => {
            let cases = (0..k.len()).map(|n| case(n, if chemin.is_empty() { t * 0.94 } else { t * 0.82 })).collect();
            let l = t * 0.26;
            s.l = t * 0.1 + l + t * 0.04;
            grille(&mut s, cases, c, t, true);
            let (haut, bas) = (s.h + t * 0.12, s.b + t * 0.12);
            let droite = s.l + t * 0.04;
            for (x, miroir) in [(t * 0.1, false), (droite, true)] {
                let trace = courbe_paren(haut + bas, l, miroir).into_iter().map(|q| q + vec2(x, -haut)).collect();
                s.dessins.push(Dessin::Trait(trace, (t * 0.066).max(1.2)));
            }
            (s.l, s.h, s.b) = (droite + l + t * 0.1, haut, bas);
        }
        Sorte::Sys(_) => {
            let cases = (0..k.len()).map(|n| case(n, t)).collect();
            let l = t * 0.42;
            s.l = l + t * 0.22;
            grille(&mut s, cases, 1, t, false);
            let haut = s.h;
            let trace = accolade(haut + s.b, l).into_iter().map(|q| q + vec2(0.0, -haut)).collect();
            s.dessins.push(Dessin::Trait(trace, (t * 0.066).max(1.2)));
        }
        Sorte::Rac => {
            let d = case(0, t);
            let (h, b, l) = (d.h.max(t * 0.74) + t * 0.12, d.b, d.l + t * 0.12);
            let x = t * 0.52;
            s.dessins.push(Dessin::Trait(vec![pos2(t * 0.06, -t * 0.22), pos2(t * 0.17, -t * 0.3), pos2(t * 0.33, b), pos2(x, -h), pos2(x + l, -h)], trait_));
            s.poser(d, x + t * 0.06, 0.0);
            (s.l, s.h) = (x + l + t * 0.04, h + t * 0.06);
        }
        Sorte::Int | Sorte::Som => {
            let (bas, haut, corps) = (case(0, petit), case(1, petit), case(2, t));
            let integrale = sorte == Sorte::Int;
            let taille = t * if integrale { 1.75 } else { 1.5 };
            let g = glyphe(p, if integrale { '∫' } else { 'Σ' }, taille, if integrale { italique() } else { romain() });
            let centre = -t * 0.26;
            let demi = t * if integrale { 0.82 } else { 0.56 };
            if integrale {
                let l = g.l.max(t * 0.6);
                s.poser(g, 0.0, centre + taille * 0.27);
                let x = l + t * 0.04;
                let large = (bas.l - t * 0.2).max(haut.l);
                s.poser(haut, x, centre - demi + petit * 0.45);
                s.poser(bas, x - t * 0.2, centre + demi + petit * 0.1);
                s.l = x + large + t * 0.14;
            } else {
                let mut dessous = fixe(p, "n=", petit);
                dessous.ajouter(bas);
                let l = g.l.max(dessous.l).max(haut.l);
                let (dg, dh, db) = ((l - g.l) / 2.0, (l - haut.l) / 2.0, (l - dessous.l) / 2.0);
                s.poser(g, dg, centre + taille * 0.34);
                let (yh, yb) = (centre - demi - haut.b - t * 0.06, centre + demi + dessous.h + t * 0.06);
                s.poser(haut, dh, yh);
                s.poser(dessous, db, yb);
                s.l = l + t * 0.16;
            }
            s.ajouter(corps);
            if integrale {
                s.l += t * 0.14;
                s.ajouter(glyphe(p, 'd', t, romain()));
                s.ajouter(glyphe(p, 'x', t, italique()));
            }
        }
        Sorte::Der => {
            let mut dx = glyphe(p, 'd', t * 0.82, romain());
            let x = glyphe(p, 'x', t * 0.82, italique());
            dx.ajouter(x);
            fraction(&mut s, glyphe(p, 'd', t * 0.82, romain()), dx, t);
            s.l += t * 0.06;
            s.ajouter(groupe(p, case(0, t), t));
            let mut en = fixe(p, "x=", petit);
            en.ajouter(case(1, petit));
            let l = en.l;
            s.poser(en, s.l + t * 0.1, t * 0.2);
            s.l += l + t * 0.14;
        }
    }
    s
}

fn fraction(s: &mut Boite, haut: Boite, bas: Boite, t: f32) {
    let (axe, jeu) = (-t * 0.26, t * 0.11);
    let l = haut.l.max(bas.l) + t * 0.26;
    let m = t * 0.07;
    let (dh, db) = (m + (l - haut.l) / 2.0, m + (l - bas.l) / 2.0);
    let (yh, yb) = (axe - jeu - haut.b, axe + jeu + bas.h);
    s.poser(haut, dh, yh);
    s.poser(bas, db, yb);
    s.dessins.push(Dessin::Trait(vec![pos2(m, axe), pos2(m + l, axe)], (t * 0.052).max(1.0)));
    s.l = l + 2.0 * m;
}

pub fn ajustee(p: &Painter, r: &Row, taille: f32, largeur: f32, mini: f32) -> Boite {
    let b = rangee(p, r, taille, &vec![]);
    if b.l <= largeur || taille <= mini {
        return b;
    }
    rangee(p, r, (taille * largeur / b.l * 0.985).max(mini), &vec![])
}
