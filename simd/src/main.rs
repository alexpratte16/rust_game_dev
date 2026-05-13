#![feature(portable_simd,vec_into_raw_parts)]
use std::{simd::f32x8, time::SystemTime};

fn main() {
    let mut x: Vec<f32> = Vec::new();
    let mut y: Vec<f32> = Vec::new();

    for i in  1..8_000_000 {
        x.push(i as f32);
        y.push(i as f32);
    }

    print!("Initial Layout: ");
    for i in 0..16 {
        print!("<{}, {}> ", x[i], y[i]);
    }
    println!();

    let mut start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();

    for i in 0..x.len() {
        x[i] = x[i] + y[i];
    }

    let mut end = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();

    println!("Naive: {:?}", end-start);

    print!("Final Layout: ");
    for i in 0..16 {
        print!("<{}, {}> ", x[i], y[i]);
    }
    println!();

    // Get raw pointer into vector.
    let x_chunks: *mut f32x8;
    {
        // decompose vector
        let(ptr, length, capacity) = x.into_raw_parts();
        x_chunks = ptr as *mut  f32x8;

        // recompose vector
        unsafe {
            x = Vec::from_raw_parts(ptr, length, capacity);
        }
    }

    // Get raw pointer into vector.
    let y_chunks: *mut f32x8;
    {
        // decompose vector
        let(ptr, length, capacity) = y.into_raw_parts();
        y_chunks = ptr as *mut  f32x8;

        // recompose vector
        unsafe {
            y = Vec::from_raw_parts(ptr, length, capacity);
        }
    }

    // Reset
    x.clear();
    y.clear();
    for i in  1..8_000_000 {
        x.push(i as f32);
        y.push(i as f32);
    }

    let chunk_count = x.len()/8;

    print!("Initial Layout: ");
    for i in 0..16 {
        print!("<{}, {}> ", x[i], y[i]);
    }
    println!();

    let mut start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();

    for i in 0..chunk_count {
        unsafe {
            *x_chunks.add(i) = *x_chunks.add(i) + *y_chunks.add(i);
        }
    }

    let mut end = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();

    println!("Naive: {:?}", end-start);

    print!("Final Layout: ");
    for i in 0..16 {
        print!("<{}, {}> ", x[i], y[i]);
    }
    println!();

}
