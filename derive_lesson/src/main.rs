#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
struct User {
    name: String,
    age: u32,
    is_admin: bool,
}

fn main() {
    let config = User::default();
    println!("Config: {:?}", config);
    // { name: "", age: 0, is_admin: false } - Default values 多分 falsely な値が初期にな気がする

    let names = vec!["John", "Jane", "Bob"];
    let users: Vec<User> = names
        .iter()
        .enumerate()
        .map(|(i, name)| User {
            name: name.to_string(),
            age: 20 + i as u32,
            is_admin: false,
        })
        .collect();
    println!("Users: {:?}", users);

    let mut users = users.clone();
    users.sort();
    println!("Users: {:?}", users);
    // 他の配列操作はiter
    users.sort_by(|a, b| a.age.cmp(&b.age));
    println!("Users: {:?}", users);

    let user = User {
        name: "John".to_string(),
        age: 20,
        is_admin: false,
    };

    // let user2 = user; ERROR!
    // let user2 = &user; OK
    let user2 = user.clone();
    println!("User2: {:?}", user2);

    println!("User: {:?}", user);
}
