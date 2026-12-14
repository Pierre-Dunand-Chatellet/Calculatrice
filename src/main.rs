#![windows_subsystem = "windows"]

mod calcul;
mod equation;
mod exact;
mod rendu;
mod saisie;

use calcul::{calculer, Val};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Event, FontFamily, FontId, Id, Key, Margin, Painter, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use equation::{resoudre, Courbe, Etape, Reglages, Resolution};
use exact::nombre;
use rendu::{ajustee, rangee, Boite};
use saisie::{contient_virgule, ecrire, fermer, lire, texte, Row, Saisie, Sorte};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const FOND: Color32 = Color32::WHITE;
const ENCRE: Color32 = Color32::from_rgb(0x12, 0x17, 0x2B);
const ROUGE: Color32 = Color32::from_rgb(0xC8, 0x32, 0x1A);
const GRIS: Color32 = Color32::from_rgb(0x5B, 0x60, 0x76);
const PALE: Color32 = Color32::from_rgb(0x7F, 0x84, 0x98);
const LIGNE: Color32 = Color32::from_rgb(0xE4, 0xE6, 0xEE);
const SURVOL: Color32 = Color32::from_rgb(0xF1, 0xF2, 0xF7);
const APPUI: Color32 = Color32::from_rgb(0xE2, 0xE4, 0xEE);
const GAUCHE: f32 = 72.0;
const DROITE: f32 = 32.0;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Calcul,
    Equation,
}

struct Ligne {
    row: Row,
    deg: bool,
    val: Result<Val, String>,
}

struct Capture {
    chemin: PathBuf,
    gestes: Vec<Event>,
    image: usize,
    finie: Arc<AtomicBool>,
}

enum Action {
    Taper(&'static str),
    Bloc(Sorte),
    Plus,
}

type Touche = (&'static str, Action, &'static str);

const CALCUL: [Touche; 15] = [
    ("\\r{\u{2002}}", Action::Taper("√"), "Racine carrée (tapez rac)"),
    ("x\\p{n}", Action::Taper("^"), "Puissance (tapez ^)"),
    ("\\f{a}{b}", Action::Taper("/"), "Fraction (tapez /)"),
    ("∫", Action::Taper("∫"), "Intégrale (tapez int)"),
    ("\\f{d}{dx}", Action::Bloc(Sorte::Der), "Nombre dérivé en un point (tapez der)"),
    ("Σ", Action::Taper("Σ"), "Somme pour n allant de… à… (tapez som)"),
    ("sin", Action::Taper("sin("), "Sinus"),
    ("cos", Action::Taper("cos("), "Cosinus"),
    ("tan", Action::Taper("tan("), "Tangente"),
    ("ln", Action::Taper("ln("), "Logarithme népérien"),
    ("e", Action::Taper("e"), "Nombre e, base de l’exponentielle"),
    ("π", Action::Taper("π"), "Pi (tapez pi)"),
    ("i", Action::Taper("i"), "Nombre complexe i"),
    ("n!", Action::Taper("!"), "Factorielle"),
    ("…", Action::Plus, "Plus de fonctions"),
];

const PLUS: [Touche; 12] = [
    ("arcsin", Action::Taper("arcsin("), "Angle dont on connaît le sinus"),
    ("arccos", Action::Taper("arccos("), "Angle dont on connaît le cosinus"),
    ("arctan", Action::Taper("arctan("), "Angle dont on connaît la tangente"),
    ("log", Action::Taper("log("), "Logarithme décimal"),
    ("exp", Action::Taper("exp("), "Exponentielle"),
    ("abs", Action::Taper("abs("), "Valeur absolue, ou module d’un complexe"),
    ("arg", Action::Taper("arg("), "Argument d’un complexe"),
    ("conj", Action::Taper("conj("), "Conjugué d’un complexe"),
    ("Re", Action::Taper("Re("), "Partie réelle"),
    ("Im", Action::Taper("Im("), "Partie imaginaire"),
    ("(", Action::Taper("("), "Ouvrir une parenthèse"),
    (")", Action::Taper(")"), "Fermer la parenthèse"),
];

const EQUATION: [Touche; 12] = [
    ("x", Action::Taper("x"), "Inconnue (n’importe quelle lettre convient)"),
    ("x\\p{2}", Action::Taper("²"), "Au carré (tapez ²)"),
    ("x\\p{n}", Action::Taper("^"), "Puissance (tapez ^)"),
    ("\\r{\u{2002}}", Action::Taper("√"), "Racine carrée (tapez rac)"),
    ("\\f{a}{b}", Action::Taper("/"), "Fraction (tapez /)"),
    ("=", Action::Taper("="), "Égal"),
    ("sin", Action::Taper("sin("), "Sinus"),
    ("cos", Action::Taper("cos("), "Cosinus"),
    ("ln", Action::Taper("ln("), "Logarithme népérien"),
    ("e", Action::Taper("e"), "Nombre e, base de l’exponentielle"),
    ("π", Action::Taper("π"), "Pi (tapez pi)"),
    ("…", Action::Plus, "Plus de fonctions"),
];

struct App {
    mode: Mode,
    feuille: Vec<Ligne>,
    corbeille: Vec<Ligne>,
    calcul: Saisie,
    equation: Saisie,
    deg: bool,
    complexes: bool,
    rayon: f64,
    apercu: Option<Val>,
    resolution: Option<Resolution>,
    erreur: Option<String>,
    info: Option<&'static str>,
    plus: bool,
    rappel: Option<usize>,
    saisir: bool,
    descendre: bool,
    fichier: Option<PathBuf>,
    capture: Option<Capture>,
}

fn fichier_feuille() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Calculatrice").join("feuille.txt"))
}

fn valeurs(f: &[Ligne]) -> Vec<Val> {
    f.iter().map(|l| l.val.clone().unwrap_or(Val::approx(exact::c(f64::NAN, 0.0)))).collect()
}

fn sauver(deg: bool, f: &[Ligne]) -> String {
    let mut s = String::from(if deg { "deg\n" } else { "rad\n" });
    for l in f {
        s += &format!("{}\t{}\n", if l.deg { "deg" } else { "rad" }, ecrire(&l.row));
    }
    s
}

fn charger(t: &str) -> (bool, Vec<Ligne>) {
    let mut lignes = t.lines();
    let deg = lignes.next() == Some("deg");
    let mut f: Vec<Ligne> = vec![];
    for (d, row) in lignes.filter_map(|l| l.split_once('\t')) {
        let (deg, row) = (d == "deg", lire(row));
        let val = calculer(&row, deg, &valeurs(&f));
        f.push(Ligne { row, deg, val });
    }
    (deg, f)
}

impl App {
    fn new(cc: &eframe::CreationContext, capture: Option<Capture>) -> Self {
        let mut polices = egui::FontDefinitions::default();
        let repli = polices.families[&FontFamily::Proportional].clone();
        let dossier = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
        for (nom, fichier, index) in [("cambria", "cambria.ttc", 0), ("cambria-math", "cambria.ttc", 1), ("cambria-i", "cambriai.ttf", 0), ("sitka", "SitkaVF.ttf", 0)] {
            if let Ok(octets) = std::fs::read(dossier.join(fichier)) {
                let mut d = egui::FontData::from_owned(octets);
                d.index = index;
                polices.font_data.insert(nom.into(), Arc::new(d));
            }
        }
        for (famille, noms) in [
            (FontFamily::Proportional, vec!["sitka", "cambria"]),
            (rendu::romain(), vec!["cambria", "cambria-math"]),
            (rendu::italique(), vec!["cambria-i", "cambria", "cambria-math"]),
        ] {
            let mut f: Vec<String> = noms.into_iter().filter(|n| polices.font_data.contains_key(*n)).map(String::from).collect();
            f.extend(repli.iter().cloned());
            polices.families.insert(famille, f);
        }
        cc.egui_ctx.set_fonts(polices);
        cc.egui_ctx.set_theme(egui::ThemePreference::Light);
        cc.egui_ctx.all_styles_mut(|s| {
            s.visuals = egui::Visuals::light();
            s.visuals.override_text_color = Some(ENCRE);
            s.visuals.panel_fill = FOND;
            s.visuals.window_fill = FOND;
            s.visuals.window_stroke = Stroke::new(1.0, GRIS);
            s.visuals.popup_shadow = egui::Shadow::NONE;
            s.spacing.item_spacing = vec2(0.0, 0.0);
            s.animation_time = 0.0;
            s.interaction.tooltip_delay = 0.4;
        });

        let fichier = if capture.is_some() { None } else { fichier_feuille() };
        let (deg, feuille) = fichier.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).map_or((false, vec![]), |t| charger(&t));
        App {
            mode: Mode::Calcul,
            feuille,
            corbeille: vec![],
            calcul: Saisie::default(),
            equation: Saisie::default(),
            deg,
            complexes: false,
            rayon: 10.0,
            apercu: None,
            resolution: None,
            erreur: None,
            info: None,
            plus: false,
            rappel: None,
            saisir: true,
            descendre: true,
            fichier,
            capture,
        }
    }

    fn enregistrer(&mut self) {
        let Some(f) = &self.fichier else { return };
        let ecrit = f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(f, sauver(self.deg, &self.feuille)));
        if ecrit.is_err() {
            self.info = Some("La feuille n’a pas pu être enregistrée sur le disque.");
        }
    }

    fn saisie(&mut self) -> &mut Saisie {
        match self.mode {
            Mode::Calcul => &mut self.calcul,
            Mode::Equation => &mut self.equation,
        }
    }

    fn change(&mut self) {
        self.erreur = None;
        self.info = None;
        match self.mode {
            Mode::Calcul => {
                self.apercu = if self.calcul.row.is_empty() { None } else { calculer(&self.calcul.row, self.deg, &valeurs(&self.feuille)).ok() };
            }
            Mode::Equation => {
                self.resolution = if self.equation.row.contains(&saisie::Item::C('=')) { self.resolue().ok() } else { None };
            }
        }
    }

    fn resolue(&self) -> Result<Resolution, String> {
        resoudre(&self.equation.row, &Reglages { deg: self.deg, complexes: self.complexes, rayon: self.rayon * self.unite(), refs: &valeurs(&self.feuille) })
    }

    fn unite(&self) -> f64 {
        if self.deg { 36.0 } else { 1.0 }
    }

    fn valider(&mut self) {
        if self.saisie().row.is_empty() {
            return;
        }
        match self.mode {
            Mode::Calcul => match calculer(&self.calcul.row, self.deg, &valeurs(&self.feuille)) {
                Ok(v) => {
                    let mut row = self.calcul.row.clone();
                    fermer(&mut row);
                    self.feuille.push(Ligne { row, deg: self.deg, val: Ok(v) });
                    self.corbeille.clear();
                    self.calcul.remplacer(vec![]);
                    self.rappel = None;
                    self.descendre = true;
                    self.change();
                    self.enregistrer();
                }
                Err(e) => self.erreur = Some(e),
            },
            Mode::Equation => match self.resolue() {
                Ok(r) => self.resolution = Some(r),
                Err(e) => self.erreur = Some(e),
            },
        }
    }

    fn frapper(&mut self, ch: char) {
        let n = self.feuille.len();
        let suite = self.mode == Mode::Calcul && self.calcul.row.is_empty() && n > 0 && "+*×/:÷^²!".contains(ch);
        let s = self.saisie();
        if suite {
            format!("r{n}").chars().for_each(|c| s.taper(c));
        }
        s.taper(ch);
    }

    fn rappeler(&mut self, haut: bool) {
        if self.mode != Mode::Calcul || self.feuille.is_empty() {
            return;
        }
        let n = self.feuille.len();
        let k = match (self.rappel, haut) {
            (None, true) => Some(n - 1),
            (Some(k), true) => Some(k.saturating_sub(1)),
            (Some(k), false) if k + 1 < n => Some(k + 1),
            _ => None,
        };
        if k.is_some() || self.rappel.is_some() {
            self.calcul.remplacer(k.map_or(vec![], |k| self.feuille[k].row.clone()));
        }
        self.rappel = k;
    }

    fn clavier(&mut self, ctx: &egui::Context) {
        let avant = self.saisie().row.clone();
        for e in ctx.input(|i| i.events.clone()) {
            match e {
                Event::Text(t) => {
                    self.saisie().memoriser();
                    t.chars().for_each(|c| self.frapper(c));
                }
                Event::Paste(t) => {
                    self.saisie().memoriser();
                    self.saisie().coller(&t);
                }
                Event::Copy | Event::Cut => self.copier(ctx),
                Event::Key { key, pressed: true, modifiers: m, .. } => match key {
                    Key::Z if m.command => self.saisie().annuler(),
                    Key::Enter => self.valider(),
                    Key::ArrowLeft => self.saisie().gauche(),
                    Key::ArrowRight | Key::Tab => self.saisie().droite(),
                    Key::ArrowUp | Key::ArrowDown => {
                        if !self.saisie().vertical(key == Key::ArrowUp) {
                            self.rappeler(key == Key::ArrowUp);
                        }
                    }
                    Key::Home => self.saisie().bord(false),
                    Key::End => self.saisie().bord(true),
                    Key::Backspace => {
                        self.saisie().memoriser();
                        self.saisie().effacer();
                    }
                    Key::Delete => {
                        self.saisie().memoriser();
                        self.saisie().supprimer();
                    }
                    Key::Escape => {
                        self.saisie().remplacer(vec![]);
                        self.rappel = None;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if self.saisie().row != avant {
            self.change();
        }
    }

    fn copier(&mut self, ctx: &egui::Context) {
        let t = match self.mode {
            Mode::Calcul => self.apercu.as_ref().or(self.feuille.last().and_then(|l| l.val.as_ref().ok())).map(|v| texte(&lire(&v.ecrire(false).1))),
            Mode::Equation => self.resolution.as_ref().map(|r| r.solutions.iter().map(|v| texte(&lire(&v.ecrire(false).1))).collect::<Vec<_>>().join(" ; ")),
        };
        if let Some(t) = t.filter(|t| !t.is_empty()) {
            ctx.copy_text(t.replace('\u{202f}', "").replace('−', "-"));
            self.info = Some("Résultat copié.");
        }
    }

    fn entete(&mut self, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(GAUCHE);
            for (m, nom) in [(Mode::Calcul, "Calcul"), (Mode::Equation, "Équation")] {
                if mot(ui, nom, 17.0, self.mode == m, true).clicked() {
                    self.mode = m;
                    self.erreur = None;
                    self.info = None;
                    self.saisir = true;
                    self.change();
                }
                ui.add_space(26.0);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(DROITE);
                let bascule = |ui: &mut Ui, a: &str, b: &str, v: &mut bool| {
                    let avant = *v;
                    for (nom, val) in [(b, true), (a, false)] {
                        if mot(ui, nom, 14.0, *v == val, false).clicked() {
                            *v = val;
                        }
                        ui.add_space(12.0);
                    }
                    avant != *v
                };
                let angle = bascule(ui, "rad", "deg", &mut self.deg);
                ui.add_space(14.0);
                let mut change = angle;
                if self.mode == Mode::Equation {
                    change |= bascule(ui, "réelles", "complexes", &mut self.complexes);
                } else if !self.feuille.is_empty() {
                    if mot(ui, "Effacer la feuille", 14.0, false, false).clicked() {
                        self.corbeille = std::mem::take(&mut self.feuille);
                        self.rappel = None;
                        self.enregistrer();
                        change = true;
                    }
                } else if !self.corbeille.is_empty() && mot(ui, "Rétablir la feuille", 14.0, false, false).clicked() {
                    self.feuille = std::mem::take(&mut self.corbeille);
                    self.enregistrer();
                    change = true;
                }
                if angle {
                    self.enregistrer();
                }
                if change {
                    self.saisir = true;
                    self.change();
                }
            });
        });
        ui.add_space(6.0);
    }

    fn champ(&mut self, ui: &mut Ui, rect: Rect, taille: f32, nom: &str) {
        let id = Id::unique("champ");
        let rep = ui.interact(rect, id, Sense::click());
        if self.saisir || ui.memory(|m| m.focused().is_none()) {
            rep.request_focus();
            self.saisir = false;
        }
        let s = self.saisie();
        let p = ui.painter().with_clip_rect(rect.expand2(vec2(4.0, 2.0)));
        let b = ajustee(&p, &s.row, taille, rect.width() - 6.0, taille * 0.5);
        let base_y = rect.center().y + (b.h - b.b) / 2.0;
        let mut base = pos2(rect.left(), base_y);
        if let Some(a) = b.arret(&s.curseur) {
            base.x -= (a.x - rect.width() + 8.0).max(0.0);
        }
        if rep.clicked() {
            if let Some(a) = rep.interact_pointer_pos().and_then(|q| b.plus_proche(q - base)) {
                s.curseur = a.curseur.clone();
            }
            rep.request_focus();
        }
        b.peindre(&p, base, ENCRE);
        if ui.memory(|m| m.has_focus(id)) {
            if let Some(a) = b.arret(&s.curseur) {
                let x = base.x + a.x + 1.0;
                p.line_segment([pos2(x, base.y + a.haut), pos2(x, base.y + a.bas)], Stroke::new(2.0, ROUGE));
            }
            let tab = !s.curseur.chemin.is_empty();
            ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { tab, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        }
        let contenu = texte(&s.row);
        rep.on_hover_cursor(egui::CursorIcon::Text).widget_info(|| {
            let mut w = WidgetInfo::text_edit(true, &contenu, &contenu, "");
            w.label = Some(nom.into());
            w
        });
    }

    fn message(&self, ui: &mut Ui) {
        let (t, couleur) = match (&self.erreur, self.info) {
            (Some(e), _) => (e.as_str(), ROUGE),
            (_, Some(i)) => (i, GRIS),
            _ => ("", GRIS),
        };
        ui.horizontal(|ui| {
            ui.set_min_height(24.0);
            ui.add_space(GAUCHE);
            ui.add(egui::Label::new(egui::RichText::new(t).size(14.5).color(couleur)).truncate());
        });
    }

    fn palette(&mut self, ui: &mut Ui) {
        let touches: &[Touche] = if self.mode == Mode::Calcul { &CALCUL } else { &EQUATION };
        let rangees: &[&[Touche]] = if self.plus { &[touches, &PLUS] } else { &[touches] };
        for r in rangees {
            let (zone, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            let (x0, l) = (zone.left() + GAUCHE - 10.0, (zone.width() - GAUCHE - DROITE + 20.0) / r.len() as f32);
            for (k, (dessin, action, aide)) in r.iter().enumerate() {
                let c = Rect::from_min_size(pos2(x0 + k as f32 * l, zone.top()), vec2(l, 42.0)).shrink2(vec2(1.0, 1.0));
                let rep = ui.interact(c, ui.scope_id().with((dessin, r.len())), Sense::click());
                fond_bouton(ui, c, &rep, matches!(action, Action::Plus) && self.plus);
                let b = rangee(ui.painter(), &lire(dessin), 18.0, &vec![]);
                let q = pos2(c.center().x - b.l / 2.0, c.center().y + (b.h - b.b) / 2.0);
                b.peindre(ui.painter(), q, ENCRE);
                rep.widget_info(|| WidgetInfo::labeled(Role::Button, true, aide));
                if rep.on_hover_text(*aide).clicked() {
                    match action {
                        Action::Plus => self.plus = !self.plus,
                        Action::Bloc(s) => {
                            self.saisie().memoriser();
                            self.saisie().bloc(*s);
                        }
                        Action::Taper(t) => {
                            self.saisie().memoriser();
                            t.chars().for_each(|ch| self.frapper(ch));
                        }
                    }
                    self.saisir = true;
                    self.change();
                }
            }
        }
        ui.add_space(8.0);
    }

    fn vue_calcul(&mut self, root: &mut Ui) {
        let cadre = egui::Frame::new().fill(FOND);
        egui::Panel::bottom("saisie").resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| {
            let l = ui.available_width();
            let y = ui.min_rect().top() + 1.0;
            ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(2.0, ENCRE));
            ui.add_space(6.0);
            let p = ui.painter().clone();
            let res = self.apercu.as_ref().map(|v| {
                let (signe, t, _) = v.ecrire(contient_virgule(&self.calcul.row));
                ajustee(&p, &lire(&format!("{signe} {t}")), 25.0, l * 0.42, 13.0)
            });
            let libre = l - GAUCHE - DROITE - res.as_ref().map_or(0.0, |b| b.l + 24.0);
            let h = ajustee(&p, &self.calcul.row, 34.0, libre - 6.0, 17.0).taille().y;
            let (zone, _) = ui.allocate_exact_size(vec2(l, (h + 22.0).max(88.0)), Sense::hover());
            if let Some(b) = res {
                let q = pos2(zone.right() - DROITE - b.l, zone.center().y + (b.h - b.b) / 2.0);
                b.peindre(&p, q, GRIS);
            }
            let champ = Rect::from_min_size(zone.min + vec2(GAUCHE, 0.0), vec2(libre, zone.height()));
            self.champ(ui, champ, 34.0, "Calcul");
            self.message(ui);
            self.palette(ui);
        });
        egui::CentralPanel::default().frame(cadre).show(root, |ui| {
            if self.feuille.is_empty() {
                let exemples = [("\\f{12!}{5!×7!}", "factorielles"), ("\\i{0}{1}{x\\p{2}}", "intégrale"), ("(3+2i)(1−i)", "nombres complexes")];
                if let Some(r) = self.accueil(ui, "Tapez un calcul, puis Entrée. Chaque ligne garde son résultat.", &exemples) {
                    self.calcul.remplacer(r);
                    self.change();
                }
                return;
            }
            let mut geste = None;
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for (k, l) in self.feuille.iter().enumerate() {
                    if let Some(g) = ligne(ui, k, l) {
                        geste = Some((k, g));
                    }
                }
                if self.descendre {
                    ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                    self.descendre = false;
                }
            });
            if let Some((k, reprendre)) = geste {
                self.calcul.memoriser();
                if reprendre {
                    self.calcul.remplacer(self.feuille[k].row.clone());
                } else {
                    format!("r{}", k + 1).chars().for_each(|c| self.calcul.taper(c));
                }
                self.saisir = true;
                self.change();
            }
        });
    }

    fn accueil(&mut self, ui: &mut Ui, consigne: &str, exemples: &[(&str, &str)]) -> Option<Row> {
        let mut choix = None;
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.add_space(GAUCHE);
            ui.label(egui::RichText::new(consigne).size(16.0).color(GRIS));
        });
        ui.add_space(14.0);
        for (t, nom) in exemples {
            let r = lire(t);
            let b = rangee(ui.painter(), &r, 23.0, &vec![]);
            let (zone, _) = ui.allocate_exact_size(vec2(ui.available_width(), (b.taille().y + 20.0).max(52.0)), Sense::hover());
            let c = Rect::from_min_max(zone.min + vec2(GAUCHE - 12.0, 0.0), zone.max - vec2(DROITE - 12.0, 0.0));
            let rep = ui.interact(c, ui.scope_id().with(t), Sense::click());
            fond_bouton(ui, c, &rep, false);
            b.peindre(ui.painter(), pos2(c.left() + 12.0, c.center().y + (b.h - b.b) / 2.0), ENCRE);
            ui.painter().text(pos2(c.right() - 12.0, c.center().y), Align2::RIGHT_CENTER, nom, FontId::proportional(14.0), GRIS);
            rep.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Essayer : {}", texte(&r))));
            if rep.clicked() {
                self.saisir = true;
                choix = Some(r);
            }
        }
        choix
    }

    fn vue_equation(&mut self, root: &mut Ui) {
        let cadre = egui::Frame::new().fill(FOND);
        egui::Panel::bottom("touches").resizable(false).show_separator_line(false).frame(cadre).show(root, |ui| self.palette(ui));
        egui::CentralPanel::default().frame(cadre).show(root, |ui| {
            let l = ui.available_width();
            let libre = l - GAUCHE - DROITE;
            let h = ajustee(ui.painter(), &self.equation.row, 38.0, libre - 6.0, 19.0).taille().y;
            let (zone, _) = ui.allocate_exact_size(vec2(l, (h + 20.0).max(72.0)), Sense::hover());
            self.champ(ui, Rect::from_min_size(zone.min + vec2(GAUCHE, 0.0), vec2(libre, zone.height())), 38.0, "Équation");
            self.message(ui);
            if self.equation.row.is_empty() {
                let exemples = [("2x\\p{2}−5x−3=0", "second degré"), ("x\\p{3}−6x\\p{2}+11x−6=0", "troisième degré"), ("cos(x)=\\f{1}{2}", "trigonométrie"), ("e\\p{x}=3−x", "sans formule")];
                if let Some(r) = self.accueil(ui, "Tapez une équation : elle se résout pendant que vous écrivez.", &exemples) {
                    self.equation.remplacer(r);
                    self.change();
                }
                return;
            }
            let Some(res) = &self.resolution else { return };
            let reste = ui.available_rect_before_wrap();
            let courbe = res.courbe.as_ref().filter(|_| reste.height() > 90.0);
            let l_gauche = if courbe.is_some() { (libre - 24.0) * 0.58 } else { libre };
            let gauche = Rect::from_min_size(reste.min + vec2(GAUCHE, 0.0), vec2(l_gauche, reste.height()));
            let (mut rayon, unite) = (self.rayon, self.unite());
            ui.scope_builder(egui::UiBuilder::new().max_rect(gauche), |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| redaction(ui, res, contient_virgule(&self.equation.row), &mut rayon, unite));
            });
            if let Some(k) = courbe {
                let r = Rect::from_min_max(pos2(gauche.right() + 24.0, reste.top()), pos2(reste.right() - DROITE, reste.bottom() - 8.0));
                let r = Rect::from_min_size(r.min, vec2(r.width(), r.height().min(r.width() * 1.35)));
                dessiner_courbe(ui, r, k, res.inconnue);
            }
            if rayon != self.rayon {
                self.rayon = rayon;
                self.saisir = true;
                self.change();
                if self.resolution.is_none() {
                    self.valider();
                }
            }
        });
    }
}

fn fond_bouton(ui: &Ui, r: Rect, rep: &Response, actif: bool) {
    let p = ui.painter();
    if rep.is_pointer_button_down_on() || actif {
        p.rect_filled(r, 4.0, APPUI);
    } else if rep.hovered() {
        p.rect_filled(r, 4.0, SURVOL);
    }
    if rep.has_focus() {
        p.rect_stroke(r, 4.0, Stroke::new(2.0, ENCRE), StrokeKind::Inside);
    }
}

fn mot(ui: &mut Ui, t: &str, taille: f32, actif: bool, souligne: bool) -> Response {
    let g = ui.painter().layout_no_wrap(t.into(), FontId::proportional(taille), Color32::PLACEHOLDER);
    let (r, rep) = ui.allocate_exact_size(vec2(g.size().x, 34.0), Sense::click());
    let couleur = if actif || rep.hovered() { ENCRE } else { GRIS };
    let q = pos2(r.left(), r.center().y - g.size().y / 2.0);
    let bas = q.y + g.size().y + 1.0;
    let l = r.x_range();
    ui.painter().galley_with_override_text_color(q, g, couleur);
    if actif {
        ui.painter().hline(l, bas + if souligne { 2.0 } else { 0.0 }, Stroke::new(if souligne { 3.0 } else { 1.5 }, if souligne { ROUGE } else { ENCRE }));
    }
    if rep.has_focus() {
        ui.painter().rect_stroke(r.expand2(vec2(5.0, 0.0)), 4.0, Stroke::new(2.0, ENCRE), StrokeKind::Inside);
    }
    rep.widget_info(|| WidgetInfo::selected(Role::Button, true, actif, t));
    rep.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn ligne(ui: &mut Ui, k: usize, l: &Ligne) -> Option<bool> {
    let p = ui.painter().clone();
    let total = ui.available_width() - GAUCHE - DROITE;
    let (signe, t, second) = match &l.val {
        Ok(v) => v.ecrire(contient_virgule(&l.row)),
        Err(_) => ("", "erreur".into(), None),
    };
    let egal = rangee(&p, &lire(signe), 27.0, &vec![]);
    let res = ajustee(&p, &lire(&t), 27.0, total * 0.5, 13.0);
    let second = second.map(|s| rangee(&p, &lire(&s), 15.0, &vec![]));
    let l_res = res.l + egal.l + 8.0;
    let expr = ajustee(&p, &l.row, 23.0, (total - l_res - 24.0).max(120.0), 11.0);
    let h_res = res.taille().y + second.as_ref().map_or(0.0, |s| s.taille().y + 10.0);
    let h = (expr.taille().y + 26.0).max(h_res + 22.0).max(72.0);
    let (zone, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    if k > 0 {
        p.hline(zone.x_range(), zone.top(), Stroke::new(1.0, LIGNE));
    }
    p.text(pos2(zone.left() + 32.0, zone.center().y), Align2::LEFT_CENTER, format!("r{}", k + 1), FontId::new(14.0, rendu::romain()), GRIS);

    let x_res = zone.right() - DROITE - l_res;
    let zone_expr = Rect::from_min_max(pos2(zone.left() + GAUCHE - 10.0, zone.top() + 5.0), pos2(zone.left() + GAUCHE + expr.l + 10.0, zone.bottom() - 4.0));
    let large = l_res.max(second.as_ref().map_or(0.0, |s| s.l));
    let zone_res = Rect::from_min_max(pos2(zone.right() - DROITE - large - 10.0, zone.top() + 5.0), pos2(zone.right() - DROITE + 10.0, zone.bottom() - 4.0));
    let id = ui.scope_id().with(("ligne", k));
    let a = ui.interact(zone_expr, id.with("calcul"), Sense::click());
    let b = ui.interact(zone_res, id.with("résultat"), Sense::click());
    fond_bouton(ui, zone_expr, &a, false);
    fond_bouton(ui, zone_res, &b, false);

    expr.peindre(&p, pos2(zone.left() + GAUCHE, zone.center().y + (expr.h - expr.b) / 2.0), ENCRE);
    let haut = zone.center().y - h_res / 2.0;
    let base = haut + res.h;
    egal.peindre(&p, pos2(x_res, base), PALE);
    res.peindre(&p, pos2(zone.right() - DROITE - res.l, base), if l.val.is_ok() { ENCRE } else { ROUGE });
    if let Some(s) = second {
        s.peindre(&p, pos2(zone.right() - DROITE - s.l, base + res.b + 10.0 + s.h), GRIS);
    }
    let lu = texte(&l.row);
    a.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Reprendre le calcul r{} : {lu}", k + 1)));
    b.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Insérer r{} : {signe} {}", k + 1, texte(&lire(&t)))));
    let unite = if l.deg { "degrés" } else { "radians" };
    if a.on_hover_text(format!("Reprendre ce calcul ({unite})")).clicked() {
        return Some(true);
    }
    let aide = l.val.as_ref().map_or_else(|e| e.clone(), |_| format!("Utiliser ce résultat (r{})", k + 1));
    b.on_hover_text(aide).clicked().then_some(false)
}

fn redaction(ui: &mut Ui, res: &Resolution, decimal: bool, rayon: &mut f64, unite: f64) {
    let l = ui.available_width() - 8.0;
    let paragraphe = |ui: &mut Ui, t: &str, taille: f32, couleur: Color32| {
        ui.add(egui::Label::new(egui::RichText::new(t).size(taille).color(couleur)).wrap());
    };
    for e in &res.etapes {
        match e {
            Etape::Texte(t) => {
                ui.add_space(8.0);
                paragraphe(ui, t, 14.5, GRIS);
                ui.add_space(3.0);
            }
            Etape::Maths(m) => {
                let r = lire(m);
                let b = ajustee(ui.painter(), &r, 21.0, l, 12.0);
                let (zone, rep) = ui.allocate_exact_size(b.taille() + vec2(0.0, 10.0), Sense::hover());
                b.peindre(ui.painter(), pos2(zone.left(), zone.top() + 5.0 + b.h), ENCRE);
                rep.widget_info(|| WidgetInfo::labeled(Role::Label, true, texte(&r)));
            }
        }
    }
    ui.add_space(12.0);
    let plusieurs = res.solutions.len() > 1;
    let boites: Vec<(Row, Boite, Option<Boite>)> = res
        .solutions
        .iter()
        .enumerate()
        .map(|(k, v)| {
            let (signe, t, second) = v.ecrire(decimal);
            let indice = if plusieurs { format!("\\b{{{}}}", k + 1) } else { String::new() };
            let r = lire(&format!("{}{indice} {signe} {t}", res.inconnue));
            let b = ajustee(ui.painter(), &r, 29.0, l, 14.0);
            (r, b, second.map(|s| rangee(ui.painter(), &lire(&s), 14.5, &vec![])))
        })
        .collect();
    let mut k = 0;
    while k < boites.len() {
        let (mut x, mut fin, mut haut, mut bas) = (0.0f32, k, 0.0f32, 0.0f32);
        while let Some((_, b, s)) = boites.get(fin) {
            let large = b.l.max(s.as_ref().map_or(0.0, |s| s.l));
            if fin > k && x + large > l {
                break;
            }
            x += large + 34.0;
            (haut, bas) = (haut.max(b.h), bas.max(b.b + s.as_ref().map_or(0.0, |s| s.taille().y + 9.0)));
            fin += 1;
        }
        let (zone, _) = ui.allocate_exact_size(vec2(l, haut + bas + 14.0), Sense::hover());
        let mut x = zone.left();
        for (j, (r, b, s)) in boites[k..fin].iter().enumerate() {
            let base = pos2(x, zone.top() + haut);
            b.peindre(ui.painter(), base, ROUGE);
            let large = b.l.max(s.as_ref().map_or(0.0, |s| s.l));
            if let Some(s) = s {
                s.peindre(ui.painter(), base + vec2(b.l - s.l.min(b.l), b.b + 9.0 + s.h), GRIS);
            }
            let c = Rect::from_min_size(pos2(x, zone.top()), vec2(large, zone.height()));
            ui.interact(c, ui.scope_id().with(("solution", k + j)), Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Label, true, texte(r)));
            x += large + 34.0;
        }
        k = fin;
    }
    ui.add_space(2.0);
    paragraphe(ui, &res.verdict, 14.5, ENCRE);
    if res.intervalle {
        ui.horizontal(|ui| {
            for (cible, possible) in [(*rayon * 10.0, *rayon < 1000.0), (*rayon / 10.0, *rayon > 10.0)] {
                if possible {
                    let t = format!("Chercher entre −{0} et {0}", nombre(cible * unite, 5));
                    let g = mot(ui, &t, 14.0, false, false);
                    ui.painter().hline(g.rect.x_range(), g.rect.center().y + 9.0, Stroke::new(1.0, PALE));
                    if g.clicked() {
                        *rayon = cible;
                    }
                    ui.add_space(20.0);
                }
            }
        });
    }
    ui.add_space(12.0);
}

fn dessiner_courbe(ui: &mut Ui, r: Rect, k: &Courbe, inconnue: char) {
    let p: Painter = ui.painter().with_clip_rect(r);
    let x = |v: f64| r.left() + ((v - k.x[0]) / (k.x[1] - k.x[0])) as f32 * r.width();
    let y = |v: f64| r.bottom() - ((v - k.y[0]) / (k.y[1] - k.y[0])) as f32 * r.height();
    let (ax, ay) = (x(0.0).clamp(r.left(), r.right()), y(0.0));
    let trait_axe = Stroke::new(1.2, ENCRE);
    p.hline(r.x_range(), ay, trait_axe);
    if (r.left()..=r.right()).contains(&x(0.0)) {
        p.vline(ax, r.y_range(), trait_axe);
    }
    let police = FontId::new(13.0, rendu::romain());
    let pres = |q: f32| k.racines.iter().any(|z| (x(z.0) - q).abs() < 13.0);
    let pas = |etendue: f64, n: f64| {
        let brut = etendue / n;
        let dix = 10f64.powf(brut.log10().floor());
        dix * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * dix >= brut).unwrap_or(10.0)
    };
    let graduations = |b: [f64; 2], s: f64| ((b[0] / s).ceil() as i64..=(b[1] / s).floor() as i64).map(move |j| j as f64 * s).filter(|v| *v != 0.0);
    for v in graduations(k.x, pas(k.x[1] - k.x[0], r.width() as f64 / 46.0)) {
        let q = x(v);
        if q > r.left() + 12.0 && q < r.right() - 12.0 && !pres(q) {
            p.vline(q, ay - 3.0..=ay + 3.0, trait_axe);
            texte_simple(&p, pos2(q, ay + 5.0), Align2::CENTER_TOP, &nombre(v, 4), &police);
        }
    }
    for v in graduations(k.y, pas(k.y[1] - k.y[0], r.height() as f64 / 64.0)) {
        let q = y(v);
        if q > r.top() + 10.0 && q < r.bottom() - 10.0 {
            p.hline(ax - 3.0..=ax + 3.0, q, trait_axe);
            let (dx, cote) = if ax > r.left() + 40.0 { (-7.0, Align2::RIGHT_CENTER) } else { (7.0, Align2::LEFT_CENTER) };
            texte_simple(&p, pos2(ax + dx, q), cote, &nombre(v, 4), &police);
        }
    }
    let mut morceau: Vec<Pos2> = vec![];
    let finir = |m: &mut Vec<Pos2>| {
        if m.len() > 1 {
            p.line(std::mem::take(m), Stroke::new(2.4, ENCRE));
        }
        m.clear();
    };
    let mut dernier = 0i8;
    for q in &k.points {
        let Some([a, b]) = q else {
            finir(&mut morceau);
            continue;
        };
        let hors = if *b > k.y[1] { 1 } else if *b < k.y[0] { -1 } else { 0 };
        if hors != 0 && dernier == -hors {
            finir(&mut morceau);
        }
        dernier = hors;
        morceau.push(pos2(x(*a), y(*b).clamp(r.top() - 60.0, r.bottom() + 60.0)));
    }
    finir(&mut morceau);
    let serrees = k.racines.windows(2).any(|w| x(w[1].0) - x(w[0].0) < 56.0);
    let nommer = k.racines.len() <= 4 && !serrees;
    for (v, t, monte) in &k.racines {
        let q = pos2(x(*v), ay);
        p.circle(q, 5.5, ROUGE, Stroke::new(2.0, FOND));
        if nommer {
            let (dx, cote) = if *monte { (-8.0, Align2::RIGHT_BOTTOM) } else { (8.0, Align2::LEFT_BOTTOM) };
            p.text(q + vec2(dx, -5.0), cote, t, FontId::new(16.0, rendu::romain()), ROUGE);
        }
    }
    let lu = k.racines.iter().map(|z| z.1.as_str()).collect::<Vec<_>>().join(", ");
    ui.interact(r, ui.scope_id().with("courbe"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Courbe de la différence entre les deux côtés selon {inconnue}. Elle coupe l’axe en : {lu}.")));
}

fn texte_simple(p: &Painter, q: Pos2, cote: Align2, t: &str, police: &FontId) {
    let t = texte(&lire(t)).replace(" × 10^", "e");
    p.text(q, cote, t, police.clone(), GRIS);
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(cap) = &mut self.capture else { return };
        raw.events.clear();
        cap.image += 1;
        let geste = cap.image.checked_sub(4).and_then(|k| cap.gestes.get(k)).cloned();
        let attente = cap.image == cap.gestes.len() + 12;
        if attente {
            let (chemin, finie) = (cap.chemin.clone(), cap.finie.clone());
            ctx.request_screenshot(move |img| {
                let _ = image::save_buffer(&chemin, img.as_raw(), img.size[0] as u32, img.size[1] as u32, image::ColorType::Rgba8);
                finie.store(true, Ordering::SeqCst);
            });
        }
        if cap.finie.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        raw.events.extend(geste);
        ctx.request_repaint();
    }

    fn ui(&mut self, root: &mut Ui, _: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        if ctx.memory(|m| m.has_focus(Id::unique("champ"))) {
            self.clavier(&ctx);
        }
        egui::Panel::top("entete").resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(FOND).inner_margin(Margin::ZERO)).show(root, |ui| self.entete(ui));
        match self.mode {
            Mode::Calcul => self.vue_calcul(root),
            Mode::Equation => self.vue_equation(root),
        }
    }
}

fn gestes(t: &str) -> Vec<Event> {
    let touche = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    let mut g = vec![];
    let mut it = t.chars();
    while let Some(ch) = it.next() {
        match ch {
            '⏎' => g.push(touche(Key::Enter)),
            '→' => g.push(touche(Key::ArrowRight)),
            '↑' => g.push(touche(Key::ArrowUp)),
            '⇥' => g.push(touche(Key::Tab)),
            '⌫' => g.push(touche(Key::Backspace)),
            '@' => {
                let ou: String = it.by_ref().take_while(|c| *c != ';').collect();
                let Some((x, y)) = ou.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) else { continue };
                let pos = pos2(x, y);
                g.push(Event::PointerMoved(pos));
                g.extend([true, false].map(|pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }));
            }
            _ => g.push(Event::Text(ch.to_string())),
        }
    }
    g
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let capture = (args.get(1).map(String::as_str) == Some("--capture") && args.len() == 6).then(|| Capture {
        chemin: args[2].clone().into(),
        gestes: gestes(&args[5]),
        image: 0,
        finie: Arc::new(AtomicBool::new(false)),
    });
    let taille = match &capture {
        Some(_) => [args[3].parse().unwrap_or(782.0), args[4].parse().unwrap_or(594.0)],
        None => [860.0, 700.0],
    };
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(taille).with_min_inner_size([640.0, 560.0]).with_active(capture.is_none()).with_title("Calculatrice");
    if let Ok(icone) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon256.png")) {
        viewport = viewport.with_icon(icone);
    }
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Calculatrice", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, capture)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feuille_gardee() {
        let (deg, f) = charger("rad\nrad\t\\f{12!}{5!×7!}\ndeg\tsin(30)\nrad\t\\r{r1}+r2\nrad\tr9\nligne abîmée\n");
        assert!(!deg);
        let res: Vec<String> = f.iter().map(|l| l.val.as_ref().map_or("erreur".into(), |v| v.ecrire(false).1)).collect();
        assert_eq!(res, ["792", "\\f{1}{2}", "\\f{1 + 12\\r{22}}{2}", "erreur"]);
        let (_, g) = charger(&sauver(true, &f));
        assert_eq!(f.iter().map(|l| &l.row).collect::<Vec<_>>(), g.iter().map(|l| &l.row).collect::<Vec<_>>());
        assert!(charger("").1.is_empty());
    }
}
