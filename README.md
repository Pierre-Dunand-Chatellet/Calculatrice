# Calculatrice

Une calculatrice pour Windows qui s'écrit comme une feuille de maths : les fractions, les racines et les intégrales s'affichent comme dans un manuel, et chaque ligne garde son résultat.

![La feuille de calcul](docs/calcul.png)

![Une équation du second degré résolue, avec sa courbe](docs/equation.png)

![Un système de trois équations résolu par le pivot de Gauss](docs/systeme.png)

![Une droite d'ajustement et son nuage de points](docs/statistiques.png)

## Télécharger

[Calculatrice.exe](https://github.com/Pierre-Dunand-Chatellet/Calculatrice/releases/latest/download/Calculatrice.exe) pour Windows 11 (pas essayé sous Windows 10) : un seul fichier, rien à installer, pas de connexion internet nécessaire.

L'exe n'est pas signé. Au premier lancement, Windows peut afficher « Windows a protégé votre ordinateur » : cliquer sur « Informations complémentaires », puis « Exécuter quand même ».

## Calcul

- Résultats exacts quand c'est possible (`5/6`, `6√22`, `2π/3`), avec la valeur décimale en dessous. `=` veut dire exact, `≈` veut dire arrondi.
- Puissances, racines, trigonométrie et fonctions réciproques (radians ou degrés), ln, log, exponentielle, factorielle, sommes, intégrales, nombre dérivé, nombres complexes (module, argument, conjugué).
- Matrices jusqu'à 6 × 6 : somme, produit, puissance, inverse, déterminant, transposée, rang, en valeurs exactes.
- `r2` réutilise le résultat de la ligne 2. Un clic sur un résultat l'insère, un clic sur un calcul le reprend.
- La feuille est gardée d'une fois sur l'autre dans `%APPDATA%\Calculatrice\feuille.txt`.

## Équation

- Degrés 1 et 2 : étapes rédigées et solutions exactes, réelles ou complexes.
- Degré 3 et plus : factorisation par les solutions évidentes, puis toutes les solutions, exactes ou approchées.
- Autres équations (sin, ln, exp, √, 1/x…) : solutions réelles cherchées entre −10 et 10, intervalle qu'on peut élargir jusqu'à ±1000.
- Courbe : molette ou boutons − et + pour zoomer, glisser pour se déplacer, double-clic pour revenir à la vue de départ.
- Systèmes linéaires jusqu'à 6 équations : pivot de Gauss rédigé ligne par ligne, y compris quand il n'y a aucune solution ou une infinité.
- Systèmes non linéaires à 2 équations et 2 inconnues : résolus par substitution, seulement si une inconnue s'isole dans l'une des équations.

## Statistiques

- Une variable, avec ou sans effectifs : moyenne, médiane, quartiles, écart type, variance, étendue et diagramme en boîte. Les quartiles suivent la définition du lycée (la plus petite valeur qui atteint 25 % ou 75 % de l'effectif) et l'écart type divise par N.
- Deux variables : droite des moindres carrés, corrélation, covariance et nuage de points.
- Une colonne de tableur se colle directement.

## Raccourcis

| Touche | Effet |
|---|---|
| `/` `^` `²` | fraction, puissance, carré |
| `rac` `pi` `int` `som` `der` | √, π, intégrale, somme, nombre dérivé |
| `mat` | matrice 2 × 2 ; `;` passe à la ligne suivante ou en ajoute une |
| Entrée (Équation) | ajouter une équation au système |
| espace (Statistiques) | valeur suivante |
| flèches, Tab, espace | passer d'une case à l'autre |
| ↑ | reprendre un calcul précédent |
| Entrée, Échap, Ctrl+Z | valider, vider, annuler |
| Ctrl+C, Ctrl+V | copier le résultat, coller un calcul |

## Compiler

Rust stable, puis `build.ps1` : il lance les tests, compile et pose l'exe dans le dossier choisi (`.\build.ps1 -Dossier C:\MesApplis\Calculatrice`). Il faut aussi MinGW (WinLibs), que le script cherche tout seul. L'appli utilise les polices Cambria et Sitka de Windows.
