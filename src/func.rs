use rand::Rng;

pub fn rand_symbol<'a>(arr: &[&'a str]) -> &'a str {
    let num: usize = rand::rng().random_range(0..=arr.len());

    for (i, n) in arr.into_iter().enumerate() {
        if i == num {
            return n;
        }
    }

    "a" // will never be returned
}
