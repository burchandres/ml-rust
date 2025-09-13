use rand::Rng;
use std::{
    collections::HashSet, 
    f64::INFINITY};


fn main() {
    println!("Hello, world!");
}

fn k_means(
    data: Vec<Vec<f64>>,
    k: usize,
    epsilon: f64
) -> Vec<Vec<f64>> {
    // choose random indices to use as centers
    let mut centers = get_initial_centers(&data, k);
    // loop until |c_{k-1} - c_{k}| < epsilon
    let mut centers_delta = INFINITY;
    while centers_delta > epsilon {
        // calculate clusters
        let mut clusters: Vec<Vec<Vec<f64>>> = vec![Vec::new(); k];
        for datum in &data {
            let distances: Vec<f64> = centers
                .iter()
                .map(|c| euclidean(&c, &datum))
                .collect();
            let closest_cluster_idx = distances
                .iter()
                .enumerate()
                .reduce(|acc, x| {if acc.1 < x.1 {acc} else {x}})
                .unwrap()
                .0;
            clusters[closest_cluster_idx].push(datum.to_vec());
        }
        // calculate new centers from above clusters
        centers = clusters
            .iter()
            .map(|cluster| get_center(cluster))
            .collect();
    }

    centers
}

fn get_initial_centers(
    data: &Vec<Vec<f64>>,
    k: usize
) -> Vec<Vec<f64>> {
    let mut rng = rand::rng();
    let data_size = data.len();
    let mut centers = Vec::with_capacity(k);
    let mut chosen_indices = HashSet::new();
    while chosen_indices.len() < k {
        let chosen_idx = rng.random_range(0..data_size);
        if chosen_indices.insert(chosen_idx) {
            centers.push(chosen_idx)
        }
    }
    
    let centers = centers
        .iter()
        .map(|x| {data[*x].clone()})
        .collect();

    centers
}

fn euclidean(x: &Vec<f64>, y: &Vec<f64>) -> f64 {
    assert!(x.len() == y.len());

    let mut euclidean_dist = 0.0;
    for i in 0..x.len() {
        let xi = x[i];
        let yi = y[i];

        euclidean_dist += (xi - yi).powi(2);
    }

    euclidean_dist.sqrt()
}

fn get_center(cluster: &Vec<Vec<f64>>) -> Vec<f64> {
    let cluster_dim = cluster[0].len();
    let mut center = Vec::with_capacity(cluster_dim);
    for i in 0..cluster_dim {
        let ith_column_sum: f64 = cluster
            .iter()
            .map(|x| x[i])
            .sum();
        center.push(ith_column_sum/(cluster_dim as f64));
    }

    center
}