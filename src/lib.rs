#[derive(Debug)]
pub struct Student {
    id: u8,
    pub age: u32,
    pub name: String,
}

impl Student {
    pub fn new(name: String, age: u32) -> Result<Self, String> {
        if name.chars().all(|x| matches!(x, 'a'..='z')) {
            Ok(Self { id: 1, name, age })
        } else {
            Err("Invalid Name".to_string())
        }
    }
}

impl Default for Student {
    fn default() -> Self {
        Self {
            id: 1,
            age: 10,
            name: "unknown".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Membership {
    new,
    casual,
    loyal,
}
impl Default for Membership {
    fn default() -> Self {
        Membership::new
    }
}
#[derive(Debug, Default, Clone)]
pub struct Customer {
    pub name: String,
    pub username: String,
    pub membership: Membership,
    pub gender: char,
    pub country: String,
    pub age: u8,
}

impl Customer {
    pub fn new(name: String) -> CustomerBuilder {
        CustomerBuilder {
            name,
            ..Default::default()
        }
    }
}

#[derive(Default)]
pub struct CustomerBuilder {
    name: String,
    username: Option<String>,
    membership: Option<Membership>,
    gender: Option<char>,
    country: Option<String>,
    age: Option<u8>,
}
impl CustomerBuilder {
    pub fn username(&mut self, username: String) -> &mut Self {
        self.username = Some(username);
        self
    }
    pub fn membership(&mut self, membership: Membership) -> &mut Self {
        self.membership = Some(membership);
        self
    }
    pub fn gender(&mut self, gender: char) -> &mut Self {
        self.gender = Some(gender);
        self
    }
    pub fn country(&mut self, country: String) -> &mut Self {
        self.country = Some(country);
        self
    }
    pub fn age(&mut self, age: u8) -> &mut Self {
        self.age = Some(age);
        self
    }

    pub fn build(&mut self) -> Customer {
        Customer {
            name: self.name.clone(),
            username: self.username.clone().unwrap_or_default(),
            membership: self.membership.clone().unwrap_or_default(),
            gender: self.gender.clone().unwrap_or_default(),
            country: self.country.clone().unwrap_or_default(),
            age: self.age.unwrap_or_default(),
        }
    }
}

struct A {
    b: B,
    c: C,
}
struct B {
    f2: u32,
}

struct C {
    f1: u32,
    f3: u32,
}

pub fn fn1(a: &mut B) -> &u32 {
    &a.f2
}
pub fn fn2(a: &mut C) -> u32 {
    a.f1 + a.f3
}
pub fn fn3(a: &mut A) {
    let x = fn1(&mut a.b);
    let y = fn2(&mut a.c);
    println!("x: {x}")
}
