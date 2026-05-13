fn main() {
    // This is allocated on the heap
    let s1 = String::from("This is a string");
    let s2 = s1;

    // Transfer ownership to s2 and s1 is invalid
    // can use .clone() to copy it
    // println!("{}", s1);
    println!("{}", s2);

    // This is fine because they are not pointers
    let i1 : i32 = 67;
    let i2 : i32 = i1;

    // we can get strings from functions
    let strn = make_string();
    println!("{}", strn);

    println!("{}", i1);
    println!("{}", i2);

    let greeting = String::from("Hello");

    greet(greeting);
    // Greet function has taken ownership of the string
    //println!("{}",greeting);

    // This passes back the reference
    let greeting_start = String::from("Hello");
    let full_greeting = greet2(greeting_start);
    println!("{}", full_greeting);
    
    let i3 : i32 = 2;
    calc(i3);

    // This is fine because integers are not pointers and are
    // pass by copy
    println!("{}", i3);

    // Reference example for not taking ownship
    let s3 = String::from("TestTest12");
    let size = get_length(&s3);
    println!("{}: {}", s3, size);

}

fn make_string() -> String {
    let strn = String::from("Get ready for this:");
    return strn;
}

fn greet(mut new_line: String){
    new_line.push_str(" World");
    println!("{}", new_line);
}

fn greet2(mut new_line: String) -> String{
    new_line.push_str(" World");
    return new_line;
}

fn calc(mut num: i32) {
    num *= 2;
    println!("{}", num);
}

fn get_length(strn: &String) -> usize {
    // & is a reference so it isn't taking ownership
    let l = strn.len();
    return l;
}