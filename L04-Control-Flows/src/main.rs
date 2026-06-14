// cargo add rand - library that enables to generate random numbers

use rand::RngExt;

fn main() {

    // mut keyword renders the variable mutable
    let mut rnd = rand::rng();

    // = makes the latter number inclusive
    let some_number = rnd.random_range(1..=100);

    println!("{} some number", some_number);

    if some_number % 2 == 0 {
        println!("{} is even", some_number);
    } else if some_number % 3 == 0 {
        println!("{} is odd", some_number);
    }

    loop {
        let number = rnd.random_range(1..=100);

        println!("random number is: {}", number);

        if number % 19 == 0 {
            println!("{} I've got the number", number);

            break;
        } else {
            continue;
        }
    }

    let mut try_count = 0;

    while try_count < 100 {
        let number = rnd.random_range(1..=100);

        if number % 23 == 0 {
            println!("I found the number {} in try #{}", number, try_count);
            break;
        }

        try_count += 1;
    }

    let mut data = get_random_numbers(10);
    data.sort();

    for (index, value) in data.iter().enumerate() {
        println!("index: {} \t, value: {}", index, value);
    }

    println!("data: {:?}", data);


    let result = check_exam_score(80);

    println!("result: {:?}", result);

}


fn get_random_numbers(upper_limit:u8) -> Vec<i32> {
    let mut rnd = rand::rng();

    let mut numbers = Vec::new();

    for _ in 0..=upper_limit {
        let n = rnd.random_range(1..100);

        if numbers.contains(&n) {
            continue;
        }

        numbers.push(n);
    }

    numbers
}

fn check_exam_score(grade:u8) -> u8 {
    if grade == 0 {
        println!("Blank Paper!")
    } else if grade <= 100 && grade >= 75 {
        println!("A Grade")
    } else if grade < 75 && grade >= 60 {
        println!("B Grade!")
    }

    grade
}