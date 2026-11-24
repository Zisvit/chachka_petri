#![forbid(unsafe_code)]

pub mod types;
pub use types::*;

#[cfg(test)]
mod tests {
    #[test]
    fn core_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
