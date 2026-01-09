pub type Unicode = u32;

pub fn str2unicode(s: &str) -> Vec<Unicode> {
    s.chars().map(|c| c as u32).collect()
}

pub fn unicode2str(u: &Vec<Unicode>) -> String {
    u.into_iter().map(|c| std::char::from_u32(*c).unwrap()).collect()
}
