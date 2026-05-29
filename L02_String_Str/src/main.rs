fn main() {
    let hero_name: &str = "Jean Claude Van Damme";
    println!("Hero name: {hero_name}\n");

    //  Manipulate string
    let short_name: String = hero_name.replace("Jean Claude Van Damme", "JCVD");

    println!("Short: {short_name}\n");

    let position = String::from("Quarter Back");

    let gibberish: String = String::from("Gibberish");
    println!("Position: {position}\n");

    let greetings = "Greetings dear young and crazy minds";
    // Extract characters starting from 0 till 10th character
    let short_greetings = greetings.get(0..10).unwrap();

    println!("Short: {} \n", short_greetings);

    let hello = "Hello";
    let world = hello.to_string();
    let hello_ref = &world;


    println!("{}", hello);
    println!("{}", world);
    println!("{}", hello_ref);
    println!("{}", hello_ref.replace("Hello", "World"));

    let konnichiva = "\u{3053}\u{3093}\u{3068}\u{3061}\u{306F}";

    println!("{}", konnichiva);

}
