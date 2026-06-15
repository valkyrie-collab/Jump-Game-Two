use std::{
    io::{
        self,
        Write,
    },
    collections::{
        VecDeque,
    },
};

fn find_goal(arr: &[i32]) -> i32 {
    let size: i32 = arr.len() as i32;
    let mut step: i32 = 0;
    let mut left: i32 = 0;
    let mut right: i32 = 0;

    while right < size - 1 {
        let mut farthest: i32 = 0;

        for xi in left..right + 1 {
            farthest = i32::max(farthest, arr[xi as usize] + xi);
        }

        left = right + 1;
        right = farthest;
        step += 1;
    }

    step
}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of the array: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut arr: Vec<i32> = vec![-1; size];

    println!("Enter the elements of arr: ");

    for xi in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        arr[xi] = if let Ok(x) = buf.trim().parse() {x} else {return;};
    }

    // let arr: Vec<i32> = vec![2, 0];
    let step: i32 = find_goal(&arr);
    println!("Step: {}", step);
}
