#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte {
    Frac,
    Exp,
    Rac,
    Int,
    Som,
    Der,
    Ind,
}
use Sorte::*;

const SORTES: [(Sorte, char, usize); 7] = [(Frac, 'f', 2), (Exp, 'p', 1), (Rac, 'r', 1), (Int, 'i', 3), (Som, 's', 3), (Der, 'd', 2), (Ind, 'b', 1)];

#[derive(Clone, PartialEq, Debug)]
pub enum Item {
    C(char),
    B(Sorte, Vec<Row>),
}
use Item::{B, C};
pub type Row = Vec<Item>;
pub type Chemin = Vec<(usize, usize)>;

pub const NOMS: [&str; 16] = ["arcsin", "arccos", "arctan", "conj", "sin", "cos", "tan", "log", "exp", "abs", "arg", "ln", "Re", "Im", "√", "r"];

pub fn nom_en(r: &[Item], p: usize) -> Option<&'static str> {
    NOMS.into_iter().find(|n| {
        n.chars().enumerate().all(|(k, ch)| r.get(p + k) == Some(&C(ch))) && (*n != "r" || matches!(r.get(p + 1), Some(C('0'..='9'))))
    })
}

pub fn lire(t: &str) -> Row {
    fn suite(it: &mut std::iter::Peekable<std::str::Chars>) -> Row {
        let mut r = vec![];
        while let Some(ch) = it.next() {
            match ch {
                '}' => break,
                '\\' => {
                    let Some(&(sorte, _, n)) = it.next().and_then(|l| SORTES.iter().find(|s| s.1 == l)) else { continue };
                    let cases = (0..n)
                        .map(|_| if it.next_if_eq(&'{').is_some() { suite(it) } else { vec![] })
                        .collect();
                    r.push(B(sorte, cases));
                }
                _ => r.push(C(ch)),
            }
        }
        r
    }
    suite(&mut t.chars().peekable())
}

pub fn ecrire(r: &[Item]) -> String {
    r.iter()
        .map(|it| match it {
            C(ch) => ch.to_string(),
            B(s, cases) => {
                let lettre = SORTES.iter().find(|x| x.0 == *s).map_or('f', |x| x.1);
                format!("\\{lettre}{}", cases.iter().map(|k| format!("{{{}}}", ecrire(k))).collect::<String>())
            }
        })
        .collect()
}

pub fn texte(r: &[Item]) -> String {
    let groupe = |k: &Row| if k.len() > 1 && !k.iter().all(|x| matches!(x, C('0'..='9' | ',' | '\u{202f}'))) { format!("({})", texte(k)) } else { texte(k) };
    r.iter()
        .map(|it| match it {
            C(ch) => ch.to_string(),
            B(Frac, k) => format!("{}/{}", groupe(&k[0]), groupe(&k[1])),
            B(Exp, k) => format!("^{}", groupe(&k[0])),
            B(Rac, k) => format!("√({})", texte(&k[0])),
            B(Int, k) => format!("intégrale de {} à {} de {} dx", texte(&k[0]), texte(&k[1]), texte(&k[2])),
            B(Som, k) => format!("somme pour n de {} à {} de {}", texte(&k[0]), texte(&k[1]), texte(&k[2])),
            B(Der, k) => format!("dérivée de {} en x = {}", texte(&k[0]), texte(&k[1])),
            B(Ind, k) => texte(&k[0]),
        })
        .collect()
}

pub fn fermer(r: &mut Row) {
    let mut n = 0i32;
    for it in r.iter_mut() {
        match it {
            C('(') => n += 1,
            C(')') => n -= 1,
            B(_, k) => k.iter_mut().for_each(fermer),
            _ => {}
        }
    }
    (0..n).for_each(|_| r.push(C(')')));
}

pub fn contient_virgule(r: &[Item]) -> bool {
    r.iter().any(|it| match it {
        C(ch) => *ch == ',',
        B(_, k) => k.iter().any(|r| contient_virgule(r)),
    })
}

#[derive(Clone, Default, PartialEq)]
pub struct Curseur {
    pub chemin: Chemin,
    pub pos: usize,
}

#[derive(Default)]
pub struct Saisie {
    pub row: Row,
    pub curseur: Curseur,
    passe: Vec<(Row, Curseur)>,
}

const PROFONDEUR: usize = 12;
const LONGUEUR: usize = 400;

impl Saisie {
    pub fn courante(&mut self) -> &mut Row {
        let mut r = &mut self.row;
        for &(i, k) in &self.curseur.chemin {
            let B(_, cases) = &mut r[i] else { unreachable!() };
            r = &mut cases[k];
        }
        r
    }

    pub fn memoriser(&mut self) {
        if self.passe.last().is_none_or(|p| p.0 != self.row) {
            self.passe.push((self.row.clone(), self.curseur.clone()));
        }
        if self.passe.len() > 200 {
            self.passe.remove(0);
        }
    }

    pub fn annuler(&mut self) {
        while let Some((row, curseur)) = self.passe.pop() {
            if row != self.row {
                (self.row, self.curseur) = (row, curseur);
                return;
            }
        }
    }

    pub fn remplacer(&mut self, row: Row) {
        self.memoriser();
        self.curseur = Curseur { chemin: vec![], pos: row.len() };
        self.row = row;
    }

    fn poser(&mut self, it: Item) {
        let pos = self.curseur.pos;
        self.courante().insert(pos, it);
        self.curseur.pos += 1;
    }

    fn entrer(&mut self, case: usize, fin: bool) {
        self.curseur.pos -= 1;
        self.curseur.chemin.push((self.curseur.pos, case));
        self.curseur.pos = 0;
        if fin {
            self.curseur.pos = self.courante().len();
        }
    }

    fn debut_operande(&mut self) -> usize {
        let fin = self.curseur.pos;
        let r = &self.courante()[..fin];
        let mut p = fin;
        while p > 0 {
            match &r[p - 1] {
                C(')') => {
                    let mut n = 0;
                    let ouvre = (0..p).rev().find(|&j| {
                        n += match r[j] {
                            C(')') => 1,
                            C('(') => -1,
                            _ => 0,
                        };
                        n == 0
                    });
                    let Some(j) = ouvre else { break };
                    p = j;
                }
                C(ch) if ch.is_alphanumeric() || ",π!√".contains(*ch) => p -= 1,
                B(..) => p -= 1,
                _ => break,
            }
        }
        p
    }

    pub fn bloc(&mut self, s: Sorte) {
        if self.curseur.chemin.len() >= PROFONDEUR {
            return;
        }
        let pos = self.curseur.pos;
        match s {
            Frac => {
                let debut = self.debut_operande();
                let haut: Row = self.courante().drain(debut..pos).collect();
                self.curseur.pos = debut;
                let vide = haut.is_empty();
                self.poser(B(Frac, vec![haut, vec![]]));
                self.entrer(if vide { 0 } else { 1 }, false);
            }
            Exp if pos > 0 && matches!(self.courante()[pos - 1], B(Exp, _)) => self.entrer(0, true),
            _ => {
                let n = SORTES.iter().find(|x| x.0 == s).map_or(1, |x| x.2);
                self.poser(B(s, vec![vec![]; n]));
                self.entrer(0, false);
            }
        }
    }

    fn remonter(&mut self, ch: char) {
        let ouvertes = |r: &[Item]| r.iter().fold(0i32, |n, it| if *it == C('(') { n + 1 } else if *it == C(')') { (n - 1).max(0) } else { n });
        let depart = self.curseur.clone();
        loop {
            let pos = self.curseur.pos;
            if ch == ')' && ouvertes(&self.courante()[..pos]) > 0 {
                return;
            }
            let Some((i, _)) = self.curseur.chemin.pop() else { break };
            self.curseur.pos = i + 1;
        }
        if ch == ')' {
            self.curseur = depart;
        }
    }

    pub fn taper(&mut self, ch: char) {
        if ch == ')' || ch == '=' {
            self.remonter(ch);
        }
        if let Some(k) = "âêîôû".chars().position(|x| x == ch) {
            self.taper('^');
            return self.taper(['a', 'e', 'i', 'o', 'u'][k]);
        }
        if self.courante().len() >= LONGUEUR {
            return;
        }
        match ch {
            '/' => self.bloc(Frac),
            '^' => self.bloc(Exp),
            '²' | '³' => {
                self.poser(B(Exp, vec![vec![C(if ch == '²' { '2' } else { '3' })]]));
            }
            '√' => self.bloc(Rac),
            '∫' => self.bloc(Int),
            'Σ' => self.bloc(Som),
            '|' => "abs(".chars().for_each(|c| self.poser(C(c))),
            '*' => self.poser(C('×')),
            '-' => self.poser(C('−')),
            ':' => self.poser(C('÷')),
            '.' => self.poser(C(',')),
            ' ' => {
                if !self.curseur.chemin.is_empty() {
                    self.curseur.pos = self.courante().len();
                    self.droite();
                }
            }
            'a'..='z' | 'A'..='Z' | '0'..='9' | '+' | '×' | '−' | '÷' | '(' | ')' | ',' | '=' | '!' | 'π' => {
                self.poser(C(ch));
                self.raccourci();
            }
            _ => {}
        }
    }

    fn raccourci(&mut self) {
        let pos = self.curseur.pos;
        let avant: String = self.courante()[..pos].iter().map(|x| if let C(c) = x { *c } else { ' ' }).collect();
        for (mot, par) in [("pi", 'π'), ("rac", '√'), ("sqrt", '√'), ("int", '∫'), ("som", 'Σ'), ("der", 'd')] {
            if avant.ends_with(mot) && !avant.ends_with("expi") {
                self.courante().drain(pos - mot.len()..pos);
                self.curseur.pos -= mot.len();
                if par == 'd' { self.bloc(Der) } else { self.taper(par) }
                return;
            }
        }
    }

    pub fn coller(&mut self, t: &str) {
        let t: String = t.trim().chars().take(LONGUEUR).collect();
        let t = t.replace("sqrt", "√").replace("pi", "π").replace("**", "^");
        for it in depuis_texte(&t.chars().collect::<Vec<_>>(), 0) {
            if self.courante().len() < LONGUEUR {
                self.poser(it);
            }
        }
    }

    pub fn gauche(&mut self) {
        let pos = self.curseur.pos;
        if pos > 0 {
            if let B(_, k) = &self.courante()[pos - 1] {
                let n = k.len() - 1;
                self.entrer(n, true);
            } else {
                self.curseur.pos -= 1;
            }
        } else if let Some((i, k)) = self.curseur.chemin.pop() {
            self.curseur.pos = i;
            if k > 0 {
                self.curseur.pos += 1;
                self.entrer(k - 1, true);
            }
        }
    }

    pub fn droite(&mut self) {
        let pos = self.curseur.pos;
        if let Some(it) = self.courante().get(pos) {
            let bloc = matches!(it, B(..));
            self.curseur.pos += 1;
            if bloc {
                self.entrer(0, false);
            }
        } else if let Some((i, k)) = self.curseur.chemin.pop() {
            self.curseur.pos = i + 1;
            let B(_, cases) = &self.courante()[i] else { return };
            if k + 1 < cases.len() {
                self.entrer(k + 1, false);
            }
        }
    }

    pub fn vertical(&mut self, haut: bool) -> bool {
        let avant = self.curseur.clone();
        while let Some((i, k)) = self.curseur.chemin.pop() {
            let B(s, _) = &self.courante()[i] else { break };
            let cible = match (s, k, haut) {
                (Frac, 1, true) | (Int | Som, 2, false) => Some(0),
                (Frac, 0, false) | (Int | Som, 0 | 2, true) => Some(1),
                (Int | Som, 1, false) => Some(0),
                _ => None,
            };
            if let Some(c) = cible {
                self.curseur.pos = i + 1;
                self.entrer(c, true);
                return true;
            }
        }
        self.curseur = avant;
        false
    }

    pub fn bord(&mut self, fin: bool) {
        self.curseur.pos = if fin { self.courante().len() } else { 0 };
    }

    pub fn effacer(&mut self) {
        let pos = self.curseur.pos;
        if pos > 0 {
            match &self.courante()[pos - 1] {
                B(_, k) if k.iter().any(|r| !r.is_empty()) => {
                    let n = k.iter().rposition(|r| !r.is_empty()).unwrap_or(0);
                    self.entrer(n, true);
                }
                _ => {
                    self.courante().remove(pos - 1);
                    self.curseur.pos -= 1;
                }
            }
        } else if let Some((i, k)) = self.curseur.chemin.pop() {
            let B(_, cases) = self.courante().remove(i) else { return };
            self.curseur.pos = i + cases[..k].iter().map(Vec::len).sum::<usize>();
            self.courante().splice(i..i, cases.into_iter().flatten());
        }
    }

    pub fn supprimer(&mut self) {
        let pos = self.curseur.pos;
        match self.courante().get(pos) {
            Some(B(_, k)) if k.iter().any(|r| !r.is_empty()) => self.droite(),
            Some(_) => {
                self.courante().remove(pos);
            }
            None => {}
        }
    }
}

fn depuis_texte(t: &[char], niveau: usize) -> Row {
    let mut r = vec![];
    let mut p = 0;
    while p < t.len() {
        let ch = t[p];
        p += 1;
        match ch {
            '^' if niveau < PROFONDEUR => {
                let debut = p;
                let mut n = 0;
                while p < t.len() {
                    match t[p] {
                        '(' => n += 1,
                        ')' if n == 0 => break,
                        ')' => n -= 1,
                        x if n > 0 || x.is_alphanumeric() || x == ',' || x == '.' || (p == debut && "-−".contains(x)) => {}
                        _ => break,
                    }
                    p += 1;
                    if n == 0 && t[p - 1] == ')' {
                        break;
                    }
                }
                let mut e = &t[debut..p];
                if e.len() > 1 && e[0] == '(' && e[e.len() - 1] == ')' {
                    e = &e[1..e.len() - 1];
                }
                r.push(B(Exp, vec![depuis_texte(e, niveau + 1)]));
            }
            '²' => r.push(B(Exp, vec![vec![C('2')]])),
            '³' => r.push(B(Exp, vec![vec![C('3')]])),
            '*' | '·' => r.push(C('×')),
            '-' => r.push(C('−')),
            '/' | ':' => r.push(C('÷')),
            '.' => r.push(C(',')),
            'a'..='z' | 'A'..='Z' | '0'..='9' | '+' | '×' | '−' | '÷' | '(' | ')' | ',' | '=' | '!' | 'π' | '√' => r.push(C(ch)),
            _ => {}
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tape(t: &str) -> Saisie {
        let mut s = Saisie::default();
        for ch in t.chars() {
            match ch {
                '>' => s.droite(),
                '<' => s.gauche(),
                '#' => s.effacer(),
                _ => s.taper(ch),
            }
        }
        s
    }

    #[test]
    fn frappe() {
        for (touches, attendu) in [
            ("ln(7)/cos(pi/6", "\\f{ln(7)}{cos(\\f{π}{6}}"),
            ("1+2x/3>+1", "1+\\f{2x}{3}+1"),
            ("2x^2>-5x-3=0", "2x\\p{2}−5x−3=0"),
            ("2x²-1", "2x\\p{2}−1"),
            ("2ê", "2\\p{e}"),
            ("rac2", "\\r{2}"),
            ("int0>1>x", "\\i{0}{1}{x}"),
            ("expi", "expi"),
            ("ln(7)/cos(pi/6)+1", "\\f{ln(7)}{cos(\\f{π}{6})+1}"),
            ("(1+x/2)^2", "(1+\\f{x}{2})\\p{2}"),
            ("x/2=x^2=", "\\f{x}{2}=x\\p{2}="),
            ("1/2)", "\\f{1}{2)}"),
            ("1/2##", "1"),
            ("3^4##5", "35"),
            ("12<<a", "a12"),
            ("/1>2 +3", "\\f{1}{2}+3"),
            ("2.5*3", "2,5×3"),
        ] {
            let s = tape(touches);
            assert_eq!(ecrire(&s.row), attendu, "{touches}");
            assert_eq!(lire(attendu), s.row);
        }
    }

    #[test]
    fn annulation_et_collage() {
        let mut s = tape("12");
        s.memoriser();
        s.taper('3');
        s.annuler();
        assert_eq!(ecrire(&s.row), "12");
        let mut s = Saisie::default();
        s.coller("sqrt(2)*x^(n+1) - x^2/4");
        assert_eq!(ecrire(&s.row), "√(2)×x\\p{n+1}−x\\p{2}÷4");
        s.coller(&"^(".repeat(5000));
        let mut r = lire("2×(1+\\f{cos(x}{2}");
        fermer(&mut r);
        assert_eq!(ecrire(&r), "2×(1+\\f{cos(x)}{2})");
    }

    #[test]
    fn jamais_hors_bornes() {
        let touches: Vec<char> = "12x/^()+rac<>#<>#int/ som^".chars().collect();
        let mut g = 12345u64;
        for _ in 0..300 {
            let mut s = Saisie::default();
            for _ in 0..120 {
                g = g.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                match (g >> 33) as usize % (touches.len() + 4) {
                    k if k < touches.len() => match touches[k] {
                        '<' => s.gauche(),
                        '>' => s.droite(),
                        '#' => s.effacer(),
                        c => s.taper(c),
                    },
                    k if k == touches.len() => s.supprimer(),
                    k if k == touches.len() + 1 => {
                        s.vertical(g % 2 == 0);
                    }
                    k if k == touches.len() + 2 => s.memoriser(),
                    _ => s.annuler(),
                }
                let pos = s.curseur.pos;
                assert!(pos <= s.courante().len());
            }
            assert_eq!(lire(&ecrire(&s.row)), s.row);
        }
    }
}
