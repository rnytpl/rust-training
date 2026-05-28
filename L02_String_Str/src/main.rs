fn main() {
    let hero_name = "Jean Claude Van Damme";
    println!("Hero name: {hero_name}\n");

    //  Manipulate string
    let short_name = hero_name.replace("Jean Claude Van Damme", "JCVD");

    println!("Short: {short_name}\n");

    let position = String::from("Quarter Back");

    println!("Position: {position}\n");

    let greetings = "Greetings dear young and crazy minds";
    // Extract characters starting from 0 till 10th character
    let short_greetings = greetings.get(0..10).unwrap();

    println!("Short: {} \n", short_greetings);

    let hello = "Hello";
    let hello_world = "hello".to_string();
    let hello_ref = &hello_world;

    println!("{}", hello);
    println!("{}", hello_world);
    println!("{}", hello_ref);

    let konnichiva = "\u{3053}\u{3093}\u{3068}\u{3061}\u{306F}";

    println!("{}", konnichiva);

}
