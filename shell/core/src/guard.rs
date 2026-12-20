/// L'installateur n'efface le disque que si l'utilisateur a tapé EFFACER.
pub fn confirmed(input: &str) -> bool {
    input.trim().eq_ignore_ascii_case("EFFACER")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn needs_the_exact_word() {
        assert!(confirmed("EFFACER"));
        assert!(confirmed("effacer "));
        assert!(!confirmed("efface"));
        assert!(!confirmed(""));
        assert!(!confirmed("EFFACER tout"));
    }
}
