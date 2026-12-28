use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut hash: HashMap<&str, u32> = HashMap::new();
    let mut tree: BTreeMap<&str, u32> = BTreeMap::new();

    for word in ["title", "email", "password", "code"] {
        hash.insert(word, 1);
        tree.insert(word, 1);
    }

    println!("HashMap: {:?}", hash.keys().collect::<Vec<&&str>>());
    println!("BTreeMap: {:?}", tree.keys().collect::<Vec<&&str>>());
}
