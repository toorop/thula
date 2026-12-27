use crate::{Config, vocabulary::Corrector};

/// Everything done to a transcript before it is pasted, in order.
pub fn finish(text: &str, corrector: &Corrector, config: &Config) -> String {
    let mut text = corrector.apply(text);
    if config.final_space && text.ends_with(['.', '!', '?', '…']) {
        text.push(' ');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vocabulary;

    #[test]
    fn a_space_only_after_a_sentence() {
        let corrector = Vocabulary::default().corrector().unwrap();
        let mut config = Config::default();
        assert_eq!(finish("Fini.", &corrector, &config), "Fini. ");
        assert_eq!(finish("Vraiment ?", &corrector, &config), "Vraiment ? ");
        assert_eq!(finish("un mot", &corrector, &config), "un mot");
        assert_eq!(finish("", &corrector, &config), "");
        config.final_space = false;
        assert_eq!(finish("Fini.", &corrector, &config), "Fini.");
    }
}
