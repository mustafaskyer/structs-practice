use structs_practice::{Customer, Student, fn1};
fn main() {
    let student = Student::new(String::from("khalid"), 4).unwrap_or_default();
    println!("{:?}", student);

    let new_user = Customer::new("Aa".to_string()).build();
    let with_username = Customer::new("Aa".to_string())
        .username("aaa".to_string())
        .build();
    println!("new user: {:?}", new_user);
    println!("new user: {:?}", with_username);
}
