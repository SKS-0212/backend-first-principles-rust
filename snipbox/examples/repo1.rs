use std::sync::{Arc, RwLock, RwLockWriteGuard};

#[derive(Default)]
struct VisitRepo {
    count: RwLock<u64>,
}

impl VisitRepo {
    fn add_visit(&self) -> u64 {
        let mut count: RwLockWriteGuard<u64> = self.count.write().unwrap();
        *count += 1;
        *count
    }
}

fn home_page(repo: &VisitRepo) -> String {
    let visits: u64 = repo.add_visit();
    format!("you are visitor number {visits}")
}

fn main() {
    let repos: Arc<VisitRepo> = Arc::new(VisitRepo::default());
    println!("{}", home_page(&repos));
    println!("{}", home_page(&repos));
    println!("{}", home_page(&repos));
}
