#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    #[test]
    fn core_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
