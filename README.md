# Calculatrice

Une calculatrice pour Windows qui s'écrit comme une feuille de maths : les fractions, les racines et les intégrales s'affichent comme dans un manuel, et chaque ligne garde son résultat.

![La feuille de calcul](docs/calcul.png)

![Une équation du second degré résolue, avec sa courbe](docs/equation.png)

## Calcul

- Résultats exacts quand c'est possible (`5/6`, `6√22`, `2π/3`), avec la valeur décimale en dessous. `=` veut dire exact, `≈` veut dire arrondi.
- Puissances, racines, trigonométrie et fonctions réciproques (radians ou degrés), ln, log, exponentielle, factorielle, sommes, intégrales, nombre dérivé, nombres complexes (module, argument, conjugué).
- `r2` réutilise le résultat de la ligne 2. Un clic sur un résultat l'insère, un clic sur un calcul le reprend.
- La feuille est gardée d'une fois sur l'autre dans `%APPDATA%\Calculatrice\feuille.txt`.

## Équation

- Degrés 1 et 2 : étapes rédigées et solutions exactes, réelles ou complexes.
- Degré 3 et plus : factorisation par les solutions évidentes, puis toutes les solutions, exactes ou approchées.
- Autres équations (sin, ln, exp, √, 1/x…) : solutions réelles cherchées entre −10 et 10, intervalle qu'on peut élargir jusqu'à ±1000.

## Raccourcis

| Touche | Effet |
|---|---|
| `/` `^` `²` | fraction, puissance, carré |
| `rac` `pi` `int` `som` `der` | √, π, intégrale, somme, nombre dérivé |
| flèches, Tab, espace | passer d'une case à l'autre |
| ↑ | reprendre un calcul précédent |
| Entrée, Échap, Ctrl+Z | valider, vider, annuler |
| Ctrl+C, Ctrl+V | copier le résultat, coller un calcul |

## Compiler

Rust stable, puis `build.ps1` : il lance les tests, compile et pose l'exe dans `E:\04_Apps\Calculatrice`. L'appli utilise les polices Cambria et Sitka de Windows.
