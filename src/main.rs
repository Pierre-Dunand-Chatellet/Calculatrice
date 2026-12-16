#![windows_subsystem = "windows"]

mod calcul;
mod equation;
mod exact;
mod matrice;
mod rendu;
mod saisie;
mod stats;
mod systeme;

use calcul::{calculer, Env, Val};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Event, FontFamily, FontId, Id, Key, Margin, Painter, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use equation::{Courbe, Etape, Reglages, Resolution, PLUSIEURS};
use exact::nombre;
use matrice::Res;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rendu::{ajustee, rangee, Boite};
use saisie::{contient_virgule, ecrire, fermer, lire, texte, Item, Row, Saisie, Sorte};
use stats::Stats;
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
    Stats,
}

struct Ligne {
    row: Row,
    deg: bool,
    val: Result<Res, String>,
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
    Taille(bool, bool),
    Ligne,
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

const MATRICE: [Touche; 9] = [
    ("\\m22{a}{b}{c}{d}", Action::Bloc(Sorte::Mat(2, 2)), "Matrice (tapez mat)"),
    ("A\\p{−1}", Action::Taper("^-1 "), "Inverse d’une matrice (tapez ^−1)"),
    ("det", Action::Taper("det("), "Déterminant"),
    ("transp", Action::Taper("transp("), "Transposée : les lignes deviennent les colonnes"),
    ("rang", Action::Taper("rang("), "Rang d’une matrice"),
    ("'+ ligne", Action::Taille(true, true), "Ajouter une ligne à la matrice (tapez ;)"),
    ("'− ligne", Action::Taille(true, false), "Enlever la ligne du curseur"),
    ("'+ col.", Action::Taille(false, true), "Ajouter une colonne à la matrice"),
    ("'− col.", Action::Taille(false, false), "Enlever la colonne du curseur"),
];

const EQUATION: [Touche; 13] = [
    ("x", Action::Taper("x"), "Inconnue (n’importe quelle lettre convient)"),
    ("x\\p{2}", Action::Taper("²"), "Au carré (tapez ²)"),
    ("x\\p{n}", Action::Taper("^"), "Puissance (tapez ^)"),
    ("\\r{\u{2002}}", Action::Taper("√"), "Racine carrée (tapez rac)"),
    ("\\f{a}{b}", Action::Taper("/"), "Fraction (tapez /)"),
    ("=", Action::Taper("="), "Égal"),
    ("{", Action::Ligne, "Système : ajouter une équation (tapez Entrée)"),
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
    equations: Vec<Saisie>,
    stats: [Saisie; 3],
    actif: usize,
    deux: bool,
    suivre: bool,
    deg: bool,
    complexes: bool,
    rayon: f64,
    apercu: Option<Res>,
    resolution: Option<Resolution>,
    stat: Option<Stats>,
    erreur: Option<String>,
    info: Option<String>,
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

fn valeurs(f: &[Ligne]) -> Vec<Res> {
    f.iter().map(|l| l.val.clone().unwrap_or(Res::Nb(Val::approx(exact::c(f64::NAN, 0.0))))).collect()
}

const SERIES: [&str; 3] = ["x", "n", "y"];

fn sauver(deg: bool, f: &[Ligne], series: &[Saisie; 3]) -> String {
    let mut s = String::from(if deg { "deg\n" } else { "rad\n" });
    for l in f {
        s += &format!("{}\t{}\n", if l.deg { "deg" } else { "rad" }, ecrire(&l.row));
    }
    for (nom, serie) in SERIES.iter().zip(series).filter(|(_, s)| !s.row.is_empty()) {
        s += &format!("{nom}\t{}\n", ecrire(&serie.row));
    }
    s
}

fn charger(t: &str) -> (bool, Vec<Ligne>, [Saisie; 3]) {
    let mut lignes = t.lines();
    let deg = lignes.next() == Some("deg");
    let mut f: Vec<Ligne> = vec![];
    let mut series = [(); 3].map(|_| Saisie::liste());
    for (d, row) in lignes.filter_map(|l| l.split_once('\t')) {
        if let Some(k) = SERIES.iter().position(|s| *s == d) {
            series[k].remplacer(lire(row));
            continue;
        }
        let (deg, row) = (d == "deg", lire(row));
        let val = calculer(&row, deg, &valeurs(&f));
        f.push(Ligne { row, deg, val });
    }
    (deg, f, series)
}

fn colorer_barre(cc: &eframe::CreationContext) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(fenetre: isize, attribut: u32, valeur: *const u32, taille: u32) -> i32;
    }
    const MODE_SOMBRE: u32 = 20;
    const COULEUR_FOND: u32 = 35;
    const COULEUR_TEXTE: u32 = 36;
    let Ok(RawWindowHandle::Win32(h)) = cc.window_handle().map(|h| h.as_raw()) else { return };
    let bgr = |c: Color32| u32::from_le_bytes([c.r(), c.g(), c.b(), 0]);
    for (attribut, valeur) in [(MODE_SOMBRE, 0), (COULEUR_FOND, bgr(FOND)), (COULEUR_TEXTE, bgr(ENCRE))] {
        unsafe { DwmSetWindowAttribute(h.hwnd.get(), attribut, &valeur, 4) };
    }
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
        colorer_barre(cc);
        cc.egui_ctx.all_styles_mut(|s| {
            s.visuals = egui::Visuals::light();
            s.visuals.override_text_color = Some(ENCRE);
            s.visuals.panel_fill = FOND;
            s.visuals.window_fill = FOND;
            s.visuals.window_stroke = Stroke::new(1.0, GRIS);
            s.visuals.popup_shadow = egui::Shadow::NONE;
            s.spacing.item_spacing = vec2(0.0, 0.0);
            s.animation_time = 0.0;
            s.scroll_animation = egui::style::ScrollAnimation::none();
            s.interaction.tooltip_delay = 0.4;
        });

        let fichier = if capture.is_some() { None } else { fichier_feuille() };
        let (deg, feuille, stats) = charger(&fichier.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default());
        App {
            mode: Mode::Calcul,
            feuille,
            corbeille: vec![],
            calcul: Saisie::default(),
            equations: vec![Saisie::default()],
            stats,
            actif: 0,
            deux: false,
            suivre: false,
            deg,
            complexes: false,
            rayon: 10.0,
            apercu: None,
            resolution: None,
            stat: None,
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
        let ecrit = f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(f, sauver(self.deg, &self.feuille, &self.stats)));
        if ecrit.is_err() {
            self.info = Some("La feuille n’a pas pu être enregistrée sur le disque.".into());
        }
    }

    fn saisie(&mut self) -> &mut Saisie {
        match self.mode {
            Mode::Calcul => &mut self.calcul,
            Mode::Equation => &mut self.equations[self.actif],
            Mode::Stats => &mut self.stats[[0, if self.deux { 2 } else { 1 }][self.actif]],
        }
    }

    fn contenu(&self) -> Vec<Row> {
        let rangees = |s: &[Saisie]| s.iter().map(|s| s.row.clone()).collect();
        match self.mode {
            Mode::Calcul => vec![self.calcul.row.clone()],
            Mode::Equation => rangees(&self.equations),
            Mode::Stats => rangees(&self.stats),
        }
    }

    fn aller(&mut self, k: usize) {
        self.actif = k;
        self.saisir = true;
    }

    fn nouvelle_ligne(&mut self) {
        if self.mode != Mode::Equation || self.equations[self.actif].row.is_empty() {
            return;
        }
        let k = self.actif + 1;
        if self.equations.get(k).is_none_or(|s| !s.row.is_empty()) {
            if self.equations.len() == systeme::MAX {
                self.info = Some(format!("Un système va jusqu’à {} équations.", systeme::MAX));
                return;
            }
            self.equations.insert(k, Saisie::default());
        }
        self.aller(k);
    }

    fn retirer_ligne(&mut self) -> bool {
        let vide = self.mode == Mode::Equation && self.equations.len() > 1 && self.equations[self.actif].row.is_empty();
        if vide {
            self.equations.remove(self.actif);
            self.aller(self.actif.saturating_sub(1));
            self.saisie().bord(true);
        }
        vide
    }

    fn voisine(&mut self, haut: bool) {
        let n = if self.mode == Mode::Equation { self.equations.len() } else { 2 };
        let k = if haut { self.actif.checked_sub(1) } else { Some(self.actif + 1).filter(|k| *k < n) };
        if let Some(k) = k {
            self.aller(k);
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
                self.resolution = None;
                if self.equations.iter().all(|s| s.row.is_empty() || s.row.contains(&Item::C('='))) && !self.equations.iter().all(|s| s.row.is_empty()) {
                    match self.resolue() {
                        Ok(r) => self.resolution = Some(r),
                        Err(e) if e.starts_with(PLUSIEURS) || e.contains("ystème") => self.info = Some(e),
                        Err(_) => {}
                    }
                }
            }
            Mode::Stats => {
                self.stat = None;
                if self.contenu().iter().any(|r| !r.is_empty()) {
                    match self.statistiques() {
                        Ok(s) => self.stat = Some(s),
                        Err(e) => self.info = Some(e),
                    }
                }
            }
        }
    }

    fn resolue(&self) -> Result<Resolution, String> {
        let refs = valeurs(&self.feuille);
        let o = Reglages { deg: self.deg, complexes: self.complexes, rayon: self.rayon * self.unite(), refs: &refs };
        let lignes: Vec<&Row> = self.equations.iter().map(|s| &s.row).filter(|r| !r.is_empty()).collect();
        match lignes[..] {
            [r] => equation::resoudre(r, &o),
            _ => systeme::resoudre(&lignes, &o),
        }
    }

    fn statistiques(&self) -> Result<Stats, String> {
        let refs = valeurs(&self.feuille);
        let [x, n, y] = &self.stats;
        if self.deux { stats::deux(&x.row, &y.row, &refs) } else { stats::une(&x.row, &n.row, &refs) }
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
                Err(e) if !e.starts_with(PLUSIEURS) => self.erreur = Some(e),
                _ => self.nouvelle_ligne(),
            },
            Mode::Stats => self.aller(1 - self.actif),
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
        let avant = self.contenu();
        for e in ctx.input(|i| i.events.clone()) {
            self.suivre |= matches!(e, Event::Text(_) | Event::Paste(_) | Event::Key { .. });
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
                            if self.mode == Mode::Calcul {
                                self.rappeler(key == Key::ArrowUp);
                            } else {
                                self.voisine(key == Key::ArrowUp);
                            }
                        }
                    }
                    Key::Home => self.saisie().bord(false),
                    Key::End => self.saisie().bord(true),
                    Key::Backspace | Key::Escape if self.retirer_ligne() => {}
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
        if self.contenu() != avant {
            self.change();
        }
    }

    fn copier(&mut self, ctx: &egui::Context) {
        let t = match self.mode {
            Mode::Calcul => self.apercu.as_ref().or(self.feuille.last().and_then(|l| l.val.as_ref().ok())).map(Res::copie),
            Mode::Equation => self.resolution.as_ref().map(|r| {
                let nom = |k: usize| r.noms.get(k).map_or(String::new(), |n| format!("{} = ", texte(&lire(n))));
                r.solutions.iter().enumerate().map(|(k, v)| format!("{}{}", nom(k), texte(&lire(&v.ecrire(false).1)))).collect::<Vec<_>>().join(" ; ")
            }),
            Mode::Stats => self.stat.as_ref().map(|s| s.lignes.iter().map(|(nom, _, v)| format!("{nom}\t{}", texte(&lire(&stats::ecrire(v).1)))).collect::<Vec<_>>().join("\n")),
        };
        if let Some(t) = t.filter(|t| !t.is_empty()) {
            ctx.copy_text(t.replace('\u{202f}', "").replace('−', "-"));
            self.info = Some("Résultat copié.".into());
        }
    }

    fn entete(&mut self, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(GAUCHE);
            for (m, nom) in [(Mode::Calcul, "Calcul"), (Mode::Equation, "Équation"), (Mode::Stats, "Statistiques")] {
                if mot(ui, nom, 17.0, self.mode == m, true).clicked() {
                    self.enregistrer();
                    self.mode = m;
                    self.actif = 0;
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
                if self.mode == Mode::Stats {
                    if bascule(ui, "une variable", "deux variables", &mut self.deux) {
                        self.aller(0);
                        self.change();
                    }
                    return;
                }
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

    fn champ(&mut self, ui: &mut Ui, rect: Rect, taille: f32, nom: &str, k: usize) {
        let id = id_champ(k);
        let rep = ui.interact(rect, id, Sense::click());
        if self.actif == k && (self.saisir || ui.memory(|m| m.focused().is_none())) {
            rep.request_focus();
            self.saisir = false;
        }
        let clic = rep.interact_pointer_pos().filter(|_| rep.clicked());
        if clic.is_some() || (!self.saisir && ui.memory(|m| m.has_focus(id))) {
            self.actif = k;
        }
        let (suivre, actif) = (self.suivre, std::mem::replace(&mut self.actif, k));
        let s = self.saisie();
        let p = ui.painter().with_clip_rect(rect.expand2(vec2(4.0, 2.0)).intersect(ui.clip_rect()));
        let b = boite_saisie(&p, s, taille, rect.width() - 6.0);
        let base_y = rect.center().y + (b.h - b.b) / 2.0;
        let mut base = pos2(rect.left(), base_y);
        if let Some(a) = b.arret(&s.curseur) {
            base.x -= (a.x - rect.width() + 8.0).max(0.0);
        }
        if let Some(q) = clic {
            if let Some(a) = b.plus_proche(q - base) {
                s.curseur = a.curseur.clone();
            }
            rep.request_focus();
        }
        b.peindre(&p, base, ENCRE);
        if ui.memory(|m| m.has_focus(id)) {
            if let Some(a) = b.arret(&s.curseur) {
                let x = base.x + a.x + 1.0;
                p.line_segment([pos2(x, base.y + a.haut), pos2(x, base.y + a.bas)], Stroke::new(2.0, ROUGE));
                if suivre && s.liste {
                    ui.scroll_to_rect(Rect::from_min_max(pos2(x, base.y + a.haut - 8.0), pos2(x, base.y + a.bas + 8.0)), None);
                }
            }
            let tab = !s.curseur.chemin.is_empty();
            ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { tab, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        }
        let contenu = texte(&s.row);
        self.actif = actif;
        rep.on_hover_cursor(egui::CursorIcon::Text).widget_info(|| {
            let mut w = WidgetInfo::text_edit(true, &contenu, &contenu, "");
            w.label = Some(nom.into());
            w
        });
    }

    fn message(&self, ui: &mut Ui) {
        let (t, couleur) = match (&self.erreur, &self.info) {
            (Some(e), _) => (e.as_str(), ROUGE),
            (_, Some(i)) => (i.as_str(), GRIS),
            _ => ("", GRIS),
        };
        ui.horizontal(|ui| {
            ui.set_min_height(24.0);
            ui.set_max_width(ui.available_width() - DROITE);
            ui.add_space(GAUCHE);
            ui.add(egui::Label::new(egui::RichText::new(t).size(14.5).color(couleur)).truncate());
        });
    }

    fn palette(&mut self, ui: &mut Ui) {
        let touches: &[Touche] = if self.mode == Mode::Calcul { &CALCUL } else { &EQUATION };
        let mut rangees: Vec<&[Touche]> = vec![touches];
        if self.plus {
            rangees.push(&PLUS);
        }
        if self.mode == Mode::Calcul && (self.plus || self.calcul.dans_matrice().is_some()) {
            rangees.push(&MATRICE);
        }
        for r in rangees {
            let (zone, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            let (x0, l) = (zone.left() + GAUCHE - 10.0, (zone.width() - GAUCHE - DROITE + 20.0) / r.len() as f32);
            for (k, (dessin, action, aide)) in r.iter().enumerate() {
                let c = Rect::from_min_size(pos2(x0 + k as f32 * l, zone.top()), vec2(l, 42.0)).shrink2(vec2(1.0, 1.0));
                let rep = ui.interact(c, ui.scope_id().with((dessin, r.len())), Sense::click());
                fond_bouton(ui, c, &rep, matches!(action, Action::Plus) && self.plus);
                if let Some(t) = dessin.strip_prefix('\'') {
                    ui.painter().text(c.center(), Align2::CENTER_CENTER, t, FontId::proportional(14.0), ENCRE);
                } else {
                    let mut b = rangee(ui.painter(), &lire(dessin), 18.0, &vec![]);
                    if b.taille().y > 34.0 {
                        b = rangee(ui.painter(), &lire(dessin), 18.0 * 34.0 / b.taille().y, &vec![]);
                    }
                    let q = pos2(c.center().x - b.l / 2.0, c.center().y + (b.h - b.b) / 2.0);
                    b.peindre(ui.painter(), q, ENCRE);
                }
                rep.widget_info(|| WidgetInfo::labeled(Role::Button, true, aide));
                if rep.on_hover_text(*aide).clicked() {
                    self.info = None;
                    self.change();
                    match action {
                        Action::Ligne => self.nouvelle_ligne(),
                        Action::Taille(ligne, plus) if self.saisie().dans_matrice().is_some() => {
                            self.saisie().memoriser();
                            self.saisie().redimensionner(*ligne, *plus);
                            self.change();
                        }
                        Action::Taille(..) => self.info = Some("Placez d’abord le curseur dans une matrice.".into()),
                        Action::Plus => self.plus = !self.plus,
                        Action::Bloc(s) => {
                            self.saisie().memoriser();
                            self.saisie().bloc(*s);
                            self.change();
                        }
                        Action::Taper(t) => {
                            self.saisie().memoriser();
                            t.chars().for_each(|ch| self.frapper(ch));
                            self.change();
                        }
                    }
                    self.saisir = true;
                }
            }
        }
        ui.add_space(8.0);
    }

    fn vue_calcul(&mut self, root: &mut Ui) {
        let cadre = egui::Frame::new().fill(FOND);
        let root_h = root.available_height();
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
            let (taille, h) = hauteur_saisie(&p, &self.calcul, 34.0, libre - 6.0, root_h * 0.36);
            let h = h.max(res.as_ref().map_or(0.0, |b| b.taille().y));
            let (zone, _) = ui.allocate_exact_size(vec2(l, (h + 22.0).max(88.0)), Sense::hover());
            if let Some(b) = res {
                let q = pos2(zone.right() - DROITE - b.l, zone.center().y + (b.h - b.b) / 2.0);
                b.peindre(&p, q, GRIS);
            }
            let champ = Rect::from_min_size(zone.min + vec2(GAUCHE, 0.0), vec2(libre, zone.height()));
            self.champ(ui, champ, taille, "Calcul", 0);
            self.message(ui);
            self.palette(ui);
        });
        egui::CentralPanel::default().frame(cadre).show(root, |ui| {
            if self.feuille.is_empty() {
                let exemples = [("\\f{12!}{5!×7!}", "factorielles"), ("\\i{0}{1}{x\\p{2}}", "intégrale"), ("(3+2i)(1−i)", "nombres complexes"), ("\\m22{1}{2}{3}{4}\\p{−1}", "matrice")];
                let consigne = "Tapez un calcul, puis Entrée. Chaque ligne garde son résultat.";
                let choix = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.accueil(ui, consigne, &exemples)).inner;
                if let Some(r) = choix {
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
            let n = self.equations.len();
            let (base, marge, mini, decale) = if n > 1 { (28.0, 12.0, 46.0, 26.0) } else { (38.0, 20.0, 72.0, 0.0) };
            let haut = ui.cursor().top();
            for k in 0..n {
                let (taille, h) = hauteur_saisie(ui.painter(), &self.equations[k], base, libre - decale - 6.0, 150.0);
                let (zone, _) = ui.allocate_exact_size(vec2(l, (h + marge).max(mini)), Sense::hover());
                if n > 1 && self.equations[k].row.is_empty() {
                    ui.painter().text(pos2(zone.left() + GAUCHE + decale + 8.0, zone.center().y), Align2::LEFT_CENTER, "autre équation du système", FontId::proportional(15.0), PALE);
                }
                let r = Rect::from_min_max(zone.min + vec2(GAUCHE + decale, 0.0), zone.max - vec2(DROITE, 0.0));
                self.champ(ui, r, taille, &format!("Équation {}", k + 1), k);
            }
            if n > 1 {
                let d = vec2(zone_x(ui) + GAUCHE, haut + 6.0);
                let trace: Vec<Pos2> = rendu::accolade(ui.cursor().top() - haut - 12.0, 13.0).into_iter().map(|q| q + d).collect();
                ui.painter().line(trace, Stroke::new(1.9, ENCRE));
            }
            self.message(ui);
            if self.equations.iter().all(|s| s.row.is_empty()) {
                let exemples = [("2x\\p{2}−5x−3=0", "second degré"), ("x\\p{3}−6x\\p{2}+11x−6=0", "troisième degré"), ("cos(x)=\\f{1}{2}", "trigonométrie"), ("e\\p{x}=3−x", "sans formule"), ("\\y2{2x+3y=7}{4x−y=1}", "système")];
                if let Some(r) = self.accueil(ui, "Tapez une équation : elle se résout pendant que vous écrivez.", &exemples) {
                    let lignes = if let [Item::B(Sorte::Sys(_), k)] = &r[..] { k.clone() } else { vec![r] };
                    self.equations = lignes.into_iter().map(Saisie::avec).collect();
                    self.aller(self.equations.len() - 1);
                    self.change();
                }
                return;
            }
            let Some(mut res) = self.resolution.take() else { return };
            let reste = ui.available_rect_before_wrap();
            let tracee = res.courbe.is_some() && reste.height() > 120.0;
            let l_gauche = if tracee { (libre - 24.0) * 0.58 } else { libre };
            let gauche = Rect::from_min_size(reste.min + vec2(GAUCHE, 0.0), vec2(l_gauche, reste.height()));
            let (mut rayon, unite) = (self.rayon, self.unite());
            let decimal = self.equations.iter().any(|s| contient_virgule(&s.row));
            ui.scope_builder(egui::UiBuilder::new().max_rect(gauche), |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| redaction(ui, &res, decimal, &mut rayon, unite));
            });
            if let Some(k) = res.courbe.as_mut().filter(|_| tracee) {
                let r = Rect::from_min_max(pos2(gauche.right() + 24.0, reste.top()), pos2(reste.right() - DROITE, reste.bottom() - 4.0));
                vue_courbe(ui, r, k, &mut Env::new(self.deg, &valeurs(&self.feuille)));
            }
            self.resolution = Some(res);
            if rayon != self.rayon {
                self.rayon = rayon;
                self.saisir = true;
                self.change();
                if self.resolution.is_none() {
                    self.erreur = self.resolue().err();
                }
            }
        });
    }

    fn vue_stats(&mut self, root: &mut Ui) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(FOND)).show(root, |ui| {
            let l = ui.available_width();
            let libre = l - GAUCHE - DROITE;
            let noms = if self.deux { ["Valeurs de x", "Valeurs de y"] } else { ["Valeurs", "Effectifs (facultatif)"] };
            let h_max = ui.available_height() * 0.42;
            egui::ScrollArea::vertical().id_salt("series").max_height(h_max).auto_shrink([false, true]).show(ui, |ui| {
                for (k, nom) in noms.iter().enumerate() {
                    let s = &self.stats[[0, if self.deux { 2 } else { 1 }][k]];
                    let h = boite_saisie(ui.painter(), s, 24.0, libre - 6.0).taille().y;
                    let (zone, _) = ui.allocate_exact_size(vec2(l, (h + 20.0).max(44.0) + 22.0), Sense::hover());
                    ui.painter().text(zone.min + vec2(GAUCHE, 6.0), Align2::LEFT_TOP, nom, FontId::proportional(14.0), GRIS);
                    let r = Rect::from_min_max(zone.min + vec2(GAUCHE, 22.0), zone.max - vec2(DROITE, 0.0));
                    self.champ(ui, r, 24.0, nom, k);
                    let actif = self.actif == k;
                    ui.painter().hline(r.x_range(), zone.bottom() - 1.0, Stroke::new(if actif { 1.5 } else { 1.0 }, if actif { ENCRE } else { LIGNE }));
                }
            });
            ui.add_space(6.0);
            self.message(ui);
            if self.contenu().iter().all(Vec::is_empty) {
                let (consigne, exemples) = if self.deux {
                    ("Tapez les x, puis les y, séparés par des espaces.", [("\\y2{1;2;3;4;5;6}{12;15;15;19;22;23}", "nuage de points")])
                } else {
                    ("Tapez les valeurs séparées par des espaces, ou collez une colonne de tableur.", [("12;15;9;14;11;15;8;17", "série de notes")])
                };
                if let Some(r) = self.accueil(ui, consigne, &exemples) {
                    if let [Item::B(_, k)] = &r[..] {
                        self.stats[0].remplacer(k[0].clone());
                        self.stats[2].remplacer(k[1].clone());
                    } else {
                        self.stats[0].remplacer(r);
                    }
                    self.aller(0);
                    self.change();
                }
                return;
            }
            let Some(mut s) = self.stat.take() else { return };
            let reste = ui.available_rect_before_wrap();
            let (x0, demi) = (reste.left() + GAUCHE, (libre - 40.0) / 2.0);
            if let Some(b) = &s.boite {
                egui::ScrollArea::vertical().id_salt("resultats").auto_shrink(false).show(ui, |ui| {
                    let n = s.lignes.len().div_ceil(2);
                    let (zone, _) = ui.allocate_exact_size(vec2(l, n as f32 * H_LIGNE + 8.0), Sense::hover());
                    for (k, lignes) in s.lignes.chunks(n).enumerate() {
                        tableau(ui, lignes, Rect::from_min_size(pos2(x0 + k as f32 * (demi + 40.0), zone.top()), vec2(demi, zone.height())));
                    }
                    let (zone, _) = ui.allocate_exact_size(vec2(l, 130.0), Sense::hover());
                    moustaches(ui, Rect::from_min_max(zone.min + vec2(GAUCHE, 16.0), zone.max - vec2(DROITE, 0.0)), b, s.lignes[1].2.z.re);
                });
            } else if let Some(k) = &mut s.courbe {
                let gauche = Rect::from_min_size(pos2(x0, reste.top()), vec2(demi, reste.height()));
                ui.scope_builder(egui::UiBuilder::new().max_rect(gauche), |ui| {
                    egui::ScrollArea::vertical().id_salt("resultats").auto_shrink(false).show(ui, |ui| {
                        if let Some(d) = &s.droite {
                            let r = lire(d);
                            let b = ajustee(ui.painter(), &r, 27.0, demi - 8.0, 14.0);
                            let (zone, rep) = ui.allocate_exact_size(vec2(demi, b.taille().y + 22.0), Sense::hover());
                            b.peindre(ui.painter(), pos2(zone.left(), zone.top() + 8.0 + b.h), ROUGE);
                            rep.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("Droite d’ajustement : {}", texte(&r))));
                        }
                        let (zone, _) = ui.allocate_exact_size(vec2(demi - 8.0, s.lignes.len() as f32 * H_LIGNE + 8.0), Sense::hover());
                        tableau(ui, &s.lignes, zone);
                    });
                });
                let r = Rect::from_min_max(pos2(gauche.right() + 40.0, reste.top()), pos2(reste.right() - DROITE, reste.bottom() - 4.0));
                vue_courbe(ui, r, k, &mut Env::new(false, &[]));
            }
            self.stat = Some(s);
        });
    }
}

const H_LIGNE: f32 = 34.0;

fn id_champ(k: usize) -> Id {
    Id::unique(("champ", k))
}

fn zone_x(ui: &Ui) -> f32 {
    ui.max_rect().left()
}

fn boite_saisie(p: &Painter, s: &Saisie, taille: f32, largeur: f32) -> Boite {
    if s.liste { rendu::liste(p, &s.row, taille, largeur) } else { ajustee(p, &s.row, taille, largeur, taille * 0.5) }
}

fn hauteur_saisie(p: &Painter, s: &Saisie, taille: f32, largeur: f32, max: f32) -> (f32, f32) {
    let h = boite_saisie(p, s, taille, largeur).taille().y;
    if h <= max {
        return (taille, h);
    }
    let taille = (taille * max / h).max(13.0);
    (taille, boite_saisie(p, s, taille, largeur).taille().y)
}

fn tableau(ui: &Ui, lignes: &[(&str, &str, Val)], r: Rect) {
    let p = ui.painter();
    for (k, (nom, symbole, v)) in lignes.iter().enumerate() {
        let y = r.top() + (k as f32 + 0.5) * H_LIGNE;
        let (signe, t) = stats::ecrire(v);
        let maths = lire(&format!("{symbole} {signe} {t}"));
        let mut b = rangee(p, &maths, 19.0, &vec![]);
        let g = p.layout_no_wrap((*nom).into(), FontId::proportional(14.5), GRIS);
        if g.size().x + b.l + 10.0 > r.width() {
            b = rangee(p, &lire(&format!("{signe} {t}")), 19.0, &vec![]);
        }
        b.peindre(p, pos2(r.right() - b.l, y + 6.0), ENCRE);
        p.galley(pos2(r.left(), y + 2.0 - g.size().y / 2.0), g, GRIS);
        p.hline(r.x_range(), y + H_LIGNE / 2.0, Stroke::new(1.0, LIGNE));
        let zone = Rect::from_center_size(pos2(r.center().x, y), vec2(r.width(), H_LIGNE));
        ui.interact(zone, ui.scope_id().with(nom), Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{nom} : {}", texte(&maths))));
    }
}

fn pas(etendue: f64, n: f64) -> f64 {
    let brut = etendue / n;
    let dix = 10f64.powf(brut.log10().floor());
    dix * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * dix >= brut).unwrap_or(10.0)
}

fn graduations(b: [f64; 2], s: f64) -> Vec<(f64, String)> {
    let chiffres = ((b[0].abs().max(b[1].abs()) / s).log10().floor() as i64 + 2).clamp(2, 14) as usize;
    ((b[0] / s).ceil() as i64..=(b[1] / s).floor() as i64).map(|j| (j as f64 * s, nombre(j as f64 * s, chiffres))).collect()
}

fn moustaches(ui: &Ui, r: Rect, b: &[f64; 5], moyenne: f64) {
    let p = ui.painter();
    let e = if b[4] > b[0] { b[4] - b[0] } else { b[0].abs().max(1.0) };
    let bornes = [b[0] - e * 0.05, b[4] + e * 0.05];
    let x = |v: f64| r.left() + ((v - bornes[0]) / (bornes[1] - bornes[0])) as f32 * r.width();
    let (y, h, axe) = (r.top() + 26.0, 20.0, r.top() + 72.0);
    let trait_ = Stroke::new(1.8, ENCRE);
    p.hline(x(b[0])..=x(b[1]), y, trait_);
    p.hline(x(b[3])..=x(b[4]), y, trait_);
    for v in [b[0], b[4]] {
        p.vline(x(v), y - h * 0.5..=y + h * 0.5, trait_);
    }
    p.rect(Rect::from_min_max(pos2(x(b[1]), y - h), pos2(x(b[3]), y + h)), 0.0, SURVOL, trait_, StrokeKind::Middle);
    p.vline(x(b[2]), y - h..=y + h, Stroke::new(3.0, ROUGE));
    p.circle(pos2(x(moyenne), y), 4.0, ENCRE, Stroke::new(1.5, FOND));
    p.hline(r.x_range(), axe, Stroke::new(1.0, PALE));
    let police = FontId::new(13.0, rendu::romain());
    for (v, t) in graduations(bornes, pas(bornes[1] - bornes[0], r.width() as f64 / 60.0)) {
        p.vline(x(v), axe - 3.0..=axe + 3.0, Stroke::new(1.0, PALE));
        texte_simple(p, pos2(x(v), axe + 6.0), Align2::CENTER_TOP, &t, &police);
    }
    let legende = "Boîte de Q1 à Q3, trait rouge : médiane, point : moyenne";
    p.text(pos2(r.left(), axe + 28.0), Align2::LEFT_TOP, legende, FontId::proportional(13.5), GRIS);
    ui.interact(r, ui.scope_id().with("boite"), Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Diagramme en boîte. {legende}.")));
}

fn bouton(ui: &Ui, r: Rect, t: &str, aide: &str) -> bool {
    let rep = ui.interact(r, ui.scope_id().with(aide), Sense::click());
    fond_bouton(ui, r, &rep, false);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, t, FontId::proportional(if t.chars().count() == 1 { 20.0 } else { 14.0 }), ENCRE);
    rep.widget_info(|| WidgetInfo::labeled(Role::Button, true, aide));
    rep.on_hover_text(aide).clicked()
}

fn vue_courbe(ui: &mut Ui, zone: Rect, k: &mut Courbe, env: &mut Env) {
    let r = Rect::from_min_size(zone.min, vec2(zone.width(), (zone.height() - 36.0).min(zone.width() * 1.35)));
    let rep = ui.interact(r, ui.scope_id().with("courbe"), Sense::CLICK | Sense::DRAG);
    let bas = Rect::from_min_size(pos2(r.right() - 32.0, r.bottom() + 4.0), vec2(32.0, 30.0));
    let (mut facteur, mut centre) = (1.0f64, [0.5f64, 0.5]);
    if bouton(ui, bas, "+", "Agrandir la courbe (ou molette)") {
        facteur = 1.0 / 1.5;
    }
    if bouton(ui, bas.translate(vec2(-36.0, 0.0)), "−", "Réduire la courbe (ou molette)") {
        facteur = 1.5;
    }
    let deplacee = [k.x, k.y] != k.depart;
    let recentrer = deplacee && bouton(ui, Rect::from_min_max(bas.min - vec2(122.0, 0.0), bas.max - vec2(72.0 - 4.0, 0.0)), "Recentrer", "Revenir à la vue de départ (ou double-clic)");
    if let Some(q) = rep.hover_pos() {
        let (molette, pince) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        if molette != 0.0 || pince != 1.0 {
            facteur = (-molette as f64 * 0.004).exp() / pince as f64;
            centre = [((q.x - r.left()) / r.width()) as f64, ((r.bottom() - q.y) / r.height()) as f64];
        }
    }
    let glisse = rep.drag_delta();
    if recentrer || rep.double_clicked() {
        let [x, y] = k.depart;
        k.cadrer(x, y, env);
    } else if facteur != 1.0 || glisse != egui::Vec2::ZERO {
        let vue = |b: [f64; 2], c: f64, d: f32, taille: f32| {
            let l = b[1] - b[0];
            let a = b[0] + l * c * (1.0 - facteur) - l * (d / taille) as f64;
            [a, a + l * facteur]
        };
        k.cadrer(vue(k.x, centre[0], glisse.x, r.width()), vue(k.y, centre[1], -glisse.y, r.height()), env);
    }
    dessiner_courbe(ui, r, k);
    let lu = k.racines.iter().map(|z| z.1.as_str()).collect::<Vec<_>>().join(", ");
    let nom = if k.nuage.is_empty() { format!("Courbe de la différence entre les deux côtés selon {}. Elle coupe l’axe en : {lu}.", k.inconnue) } else { "Nuage de points et droite d’ajustement.".into() };
    rep.widget_info(|| WidgetInfo::labeled(Role::Image, true, &nom));
    rep.on_hover_cursor(egui::CursorIcon::Grab).on_hover_and_drag_cursor(egui::CursorIcon::Grabbing);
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
    let couples = res.noms.iter().any(|n| n.contains('\\'));
    let boites: Vec<(Row, Boite, Option<Boite>)> = res
        .solutions
        .iter()
        .enumerate()
        .map(|(k, v)| {
            let (signe, t, second) = v.ecrire(decimal);
            let indice = if plusieurs { format!("\\b{{{}}}", k + 1) } else { String::new() };
            let nom = res.noms.get(k).cloned().unwrap_or_else(|| format!("{}{indice}", res.inconnue));
            let r = lire(&format!("{nom} {signe} {t}"));
            let b = ajustee(ui.painter(), &r, 29.0, l, 14.0);
            (r, b, second.map(|s| rangee(ui.painter(), &lire(&s), 14.5, &vec![])))
        })
        .collect();
    let mut k = 0;
    while k < boites.len() {
        let (mut x, mut fin, mut haut, mut bas) = (0.0f32, k, 0.0f32, 0.0f32);
        while let Some((_, b, s)) = boites.get(fin) {
            let large = b.l.max(s.as_ref().map_or(0.0, |s| s.l));
            if fin > k && (x + large > l || (couples && fin == k + 2)) {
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

fn dessiner_courbe(ui: &Ui, r: Rect, k: &Courbe) {
    let p: Painter = ui.painter().with_clip_rect(r);
    let x = |v: f64| r.left() + ((v - k.x[0]) / (k.x[1] - k.x[0])) as f32 * r.width();
    let y = |v: f64| r.bottom() - ((v - k.y[0]) / (k.y[1] - k.y[0])) as f32 * r.height();
    let (ax, ay) = (x(0.0).clamp(r.left() + 1.0, r.right() - 1.0), y(0.0).clamp(r.top() + 1.0, r.bottom() - 1.0));
    let trait_axe = Stroke::new(1.2, ENCRE);
    let axe_visible = r.y_range().contains(y(0.0));
    p.hline(r.x_range(), ay, if axe_visible { trait_axe } else { Stroke::new(1.0, LIGNE) });
    p.vline(ax, r.y_range(), if r.x_range().contains(x(0.0)) { trait_axe } else { Stroke::new(1.0, LIGNE) });
    let police = FontId::new(13.0, rendu::romain());
    let pres = |q: f32| axe_visible && k.racines.iter().any(|z| (x(z.0) - q).abs() < 13.0);
    let large = p.layout_no_wrap(nombre(k.x[1], 14), police.clone(), GRIS).size().x.min(60.0).max(if k.x == k.depart[0] { 0.0 } else { 36.0 });
    let ecart_x = if k.x == k.depart[0] && k.nuage.is_empty() { 46.0 } else { large + 26.0 };
    for (v, t) in graduations(k.x, pas(k.x[1] - k.x[0], (r.width() / ecart_x) as f64)).into_iter().filter(|g| g.0 != 0.0) {
        let q = x(v);
        if q > r.left() + 12.0 && q < r.right() - 12.0 && !pres(q) {
            p.vline(q, ay - 3.0..=ay + 3.0, trait_axe);
            let (dy, cote) = if ay < r.bottom() - 22.0 { (5.0, Align2::CENTER_TOP) } else { (-5.0, Align2::CENTER_BOTTOM) };
            texte_simple(&p, pos2(q, ay + dy), cote, &t, &police);
        }
    }
    for (v, t) in graduations(k.y, pas(k.y[1] - k.y[0], r.height() as f64 / 64.0)).into_iter().filter(|g| g.0 != 0.0) {
        let q = y(v);
        if q > r.top() + 10.0 && q < r.bottom() - 10.0 {
            p.hline(ax - 3.0..=ax + 3.0, q, trait_axe);
            let (dx, cote) = if ax > r.left() + 40.0 { (-7.0, Align2::RIGHT_CENTER) } else { (7.0, Align2::LEFT_CENTER) };
            texte_simple(&p, pos2(ax + dx, q), cote, &t, &police);
        }
    }
    let mut morceau: Vec<Pos2> = vec![];
    let finir = |m: &mut Vec<Pos2>| {
        if m.len() > 1 {
            p.line(std::mem::take(m), Stroke::new(2.4, if k.nuage.is_empty() { ENCRE } else { ROUGE }));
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
    for q in &k.nuage {
        p.circle(pos2(x(q[0]), y(q[1])), 5.0, ENCRE, Stroke::new(1.5, FOND));
    }
    for (v, t, monte) in k.racines.iter().filter(|_| axe_visible) {
        let q = pos2(x(*v), ay);
        p.circle(q, 5.5, ROUGE, Stroke::new(2.0, FOND));
        if nommer {
            let (dx, cote) = if *monte { (-8.0, Align2::RIGHT_BOTTOM) } else { (8.0, Align2::LEFT_BOTTOM) };
            p.text(q + vec2(dx, -5.0), cote, t, FontId::new(16.0, rendu::romain()), ROUGE);
        }
    }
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
        self.suivre = false;
        if (0..systeme::MAX).any(|k| ctx.memory(|m| m.has_focus(id_champ(k)))) {
            self.clavier(&ctx);
        }
        egui::Panel::top("entete").resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(FOND).inner_margin(Margin::ZERO)).show(root, |ui| self.entete(ui));
        match self.mode {
            Mode::Calcul => self.vue_calcul(root),
            Mode::Equation => self.vue_equation(root),
            Mode::Stats => self.vue_stats(root),
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.enregistrer();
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
            '~' | '%' => {
                let v: Vec<f32> = it.by_ref().take_while(|c| *c != ';').collect::<String>().split(',').filter_map(|v| v.parse().ok()).collect();
                let appui = |pos, pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
                match (ch, &v[..]) {
                    ('~', [x, y, d]) => {
                        g.push(Event::PointerMoved(pos2(*x, *y)));
                        g.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, *d), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() });
                    }
                    ('%', [x, y, x2, y2]) => {
                        let (a, b) = (pos2(*x, *y), pos2(*x2, *y2));
                        g.extend([Event::PointerMoved(a), appui(a, true), Event::PointerMoved(a.lerp(b, 0.5)), Event::PointerMoved(b), appui(b, false)]);
                    }
                    _ => {}
                }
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
        let (deg, f, series) = charger("rad\nrad\t\\f{12!}{5!×7!}\ndeg\tsin(30)\nrad\t\\r{r1}+r2\nrad\tr9\nligne abîmée\nx\t12;\\f{1}{3}\n");
        assert!(!deg);
        let res: Vec<String> = f.iter().map(|l| l.val.as_ref().map_or("erreur".into(), |v| v.ecrire(false).1)).collect();
        assert_eq!(res, ["792", "\\f{1}{2}", "\\f{1 + 12\\r{22}}{2}", "erreur"]);
        assert_eq!(ecrire(&series[0].row), "12;\\f{1}{3}");
        let (_, g, s) = charger(&sauver(true, &f, &series));
        assert!(s[0].liste && s[0].row == series[0].row && s[2].row.is_empty());
        assert_eq!(f.iter().map(|l| &l.row).collect::<Vec<_>>(), g.iter().map(|l| &l.row).collect::<Vec<_>>());
        assert!(charger("").1.is_empty());
    }
}
