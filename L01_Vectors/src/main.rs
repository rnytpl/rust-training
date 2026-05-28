fn main() {

    let mut scores :Vec<u16> = vec![10, 20, 30, 40, 10, 80];

    scores.push(5);

    // {:?} Print the vector using debug trait
    println!("{scores:#?}");

    for s in scores.iter() {
        println!("{}", s);
    }

    let last_score = scores.pop().unwrap();

    println!("{:?}", last_score);

    // Colors
    let mut colors = Vec::new();

    colors.push(String::from("Blue"));
    colors.push(String::from("Yellow"));
    colors.push(String::from("Red"));
    colors.push(String::from("Green"));

    println!("{:?}", colors);

    colors.reverse();

    println!("{:?}", colors);

    let codes :Vec<u8> = (50..=100).collect();

    println!("{:?}", codes);

    let numbers = (1..=9).collect::<Vec<u8>>();

    let first_two = numbers[0..2].to_vec();

    println!("{:?}", first_two);
}
