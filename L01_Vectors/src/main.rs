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

    // Range literal, last number is inclusive
    // = Means inclusive
    // Exclusive is without equal '=' sign
    let codes: Vec<u8> = (50..=100).collect();
    let codes1: Vec<u8>= (50..=100).collect();
    let codes2: Vec<u8> = (50..100).collect();
    println!("{:?}", codes);
    println!("{:?}", codes1);
    println!("{:?}", codes2);

    let numbers: Vec<u8> = (1..=9).collect();

    // Extracts first two numbers starting from index 0 and to index 2 (exclusive)
    // Cloning into a new vector variable first_two
    let first_two = numbers[0..2].to_vec();

    println!("{:?}", first_two);
}
