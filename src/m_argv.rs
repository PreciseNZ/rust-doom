pub fn check_param(check: &str) -> usize {
    let _argv: Vec<String> = env::args().collect();
    let index = _argv.iter().position(|x| x == check);
    if let Some(location) = index {
        return location;
    } else {
        return 0;
    }
}
