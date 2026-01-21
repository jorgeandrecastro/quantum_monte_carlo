# Quantum Monte Carlo (Rust)

Implémentation minimaliste et performante d’une simulation **Monte Carlo de type Metropolis-Hastings** en Rust, inspirée de la mécanique quantique.

L’objectif n’est pas l’abstraction, mais la **compréhension physique et numérique** :
- échantillonnage d’une distribution de probabilité \( |\psi(x)|^2 \)
- contrôle explicite des hypothèses
- exécution déterministe et légère

---

## Principe

La simulation réalise une marche aléatoire contrainte sur l’intervalle \([0, 1]\) afin d’échantillonner une distribution cible définie par :

\[
|\psi(x)|^2 = \sin^2(2\pi x)
\]

À chaque itération :
1. Proposition d’un nouvel état \( x' = x + \delta \cdot \eta \)
2. Calcul du ratio d’acceptation :
   \[
   \alpha = \frac{|\psi(x')|^2}{|\psi(x)|^2}
   \]
3. Acceptation ou rejet selon le critère de Metropolis

---

## Choix techniques

- **Langage** : Rust (sécurité mémoire, performance, contrôle explicite)
- **Génération aléatoire** : `rand::Rng`
- **Allocation mémoire** : pré-allocation du vecteur de positions
- **Visualisation** : histogramme ASCII pour rester 100 % terminal / portable
- **Aucune dépendance lourde**, aucune abstraction inutile

---

## Code principal (extrait)

```rust
let next_x = x + rng.random_range(-delta..delta);

if next_x >= 0.0 && next_x <= 1.0 {
    let p_old = (std::f64::consts::PI * 2.0 * x).sin().powi(2);
    let p_new = (std::f64::consts::PI * 2.0 * next_x).sin().powi(2);

    let acceptance_ratio = p_new / p_old;

    if acceptance_ratio >= 1.0 || rng.random::<f64>() < acceptance_ratio {
        x = next_x;
    }
}
