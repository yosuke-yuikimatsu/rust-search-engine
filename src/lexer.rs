#[derive(Debug)]
pub struct Lexer<'a> {
    content: &'a [char],
}

impl<'a> Lexer<'a> {
    pub fn new(content: &'a [char]) -> Self {
        Self { content }
    }

    fn trim_left(&mut self) {
        while self.content.len() > 0 && self.content[0].is_whitespace() {
            self.content = &self.content[1..];
        }
    }

    fn chop(&mut self, n: usize) -> &'a [char] {
        let result = &self.content[0..n];
        self.content = &self.content[n..];
        return result;
    }

    fn chop_while<P: Fn(&char) -> bool>(&mut self, predicate: P) -> &'a [char] {
        let mut n = 0;
        while n < self.content.len() && predicate(&self.content[n]) {
            n += 1;
        }

        return self.chop(n);
    }

    pub fn next_token(&mut self) -> Option<String> {
        self.trim_left();

        if self.content.len() == 0 {
            return None;
        }

        if self.content[0].is_alphabetic() {
            return Some(
                self.chop_while(|x| x.is_alphanumeric())
                    .into_iter()
                    .map(|ch| ch.to_ascii_uppercase())
                    .collect(),
            );
        }

        if self.content[0].is_numeric() {
            return Some(
                self.chop_while(|x| x.is_numeric())
                    .into_iter()
                    .map(|ch| ch.to_ascii_uppercase())
                    .collect(),
            );
        }

        Some(
            self.chop(1)
                .into_iter()
                .map(|ch| ch.to_ascii_uppercase())
                .collect(),
        )
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}
