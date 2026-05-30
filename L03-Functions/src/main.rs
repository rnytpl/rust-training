fn main() {
    print_greetings("Hello World");

    let result = sum_fn(5,10);
    println!("{result}\n");

    let numbers = vec![1, 2, 3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31];

    println!("{:?}", numbers);

    let odd_numbers = get_odds(&numbers);
    println!("{:?}", odd_numbers);
    let even_numbers = get_evens(&numbers);
    println!("{:?}", even_numbers);
}
/// Greetings function
fn print_greetings(text: &str) {
    println!("{}", text);
}

/// Sum Function
fn sum_fn(value1: i32, value2: i32) -> i32
{
    value1 + value2
}

/// Get odds function
fn get_odds(numbers: &[i32]) -> Vec<i32> {
    let mut result:Vec<i32> = Vec::new();

    for n in numbers {
        if n % 2 == 0 {
            result.push(*n);
        }
    }

    result
}

/// Get evens function
fn get_evens(numbers: &[i32]) -> Vec<i32> {

    let mut result:Vec<i32> = Vec::new();

    for n in numbers {
        if n % 2 != 0 {
            result.push(*n);
        }
    }

    result

}