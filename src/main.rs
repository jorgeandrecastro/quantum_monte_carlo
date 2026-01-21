use rand::Rng; 

fn main() {
    let mut rng = rand::rng(); // La nouvelle syntaxe standard

    let num_steps = 100_000;
    let mut x = 0.5;
    let delta = 0.1;
    let mut positions = Vec::with_capacity(num_steps);

    println!("Simulation Monte Carlo  ...");

    for _ in 0..num_steps {
        // Nouveau nom : random_range
        let next_x = x + rng.random_range(-delta..delta);

        if next_x >= 0.0 && next_x <= 1.0 {
            //let p_old = (std::f64::consts::PI * x).sin().powi(2);
            //let p_new = (std::f64::consts::PI * next_x).sin().powi(2);
            let p_old = (std::f64::consts::PI * 2.0 * x).sin().powi(2);
            let p_new = (std::f64::consts::PI * 2.0 * next_x).sin().powi(2);

            let acceptance_ratio = p_new / p_old;

            // Nouveau nom : random() au lieu de gen()
            if acceptance_ratio >= 1.0 || rng.random::<f64>() < acceptance_ratio {
                x = next_x;
            }
        }
        positions.push(x);
    }

    println!("\nRésultat de la distribution :");
    visualize_distribution(&positions, 20);
}

fn visualize_distribution(data: &[f64], bins: usize) {
    let mut counts = vec![0; bins];
    for &x in data {
        let b = (x * bins as f64).floor() as usize;
        if b < bins { counts[b] += 1; }
    }
    let max = *counts.iter().max().unwrap_or(&1);
    for count in counts {
        let bar = "*".repeat((count * 50 / max) as usize);
        println!("{}", bar);
    }
}