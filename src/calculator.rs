//! Arithmetic operations for the calculator.

/// Supported arithmetic operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operation {
    /// Parse an operation from its symbol.
    pub fn from_symbol(symbol: &str) -> Option<Self> {
        match symbol.trim() {
            "+" => Some(Self::Add),
            "-" => Some(Self::Subtract),
            "*" | "x" | "X" => Some(Self::Multiply),
            "/" => Some(Self::Divide),
            _ => None,
        }
    }
}

/// Calculate `left <operation> right`.
///
/// Returns `None` when dividing by zero.
pub fn calculate(left: f64, operation: Operation, right: f64) -> Option<f64> {
    match operation {
        Operation::Add => Some(left + right),
        Operation::Subtract => Some(left - right),
        Operation::Multiply => Some(left * right),
        Operation::Divide if right != 0.0 => Some(left / right),
        Operation::Divide => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{calculate, Operation};

    #[test]
    fn addition_works() {
        assert_eq!(calculate(2.0, Operation::Add, 3.0), Some(5.0));
    }

    #[test]
    fn subtraction_works() {
        assert_eq!(calculate(7.0, Operation::Subtract, 4.0), Some(3.0));
    }

    #[test]
    fn multiplication_works() {
        assert_eq!(calculate(3.0, Operation::Multiply, 4.0), Some(12.0));
    }

    #[test]
    fn division_works() {
        assert_eq!(calculate(8.0, Operation::Divide, 2.0), Some(4.0));
    }

    #[test]
    fn division_by_zero_is_rejected() {
        assert_eq!(calculate(8.0, Operation::Divide, 0.0), None);
    }

    #[test]
    fn operation_symbols_are_parsed() {
        assert_eq!(Operation::from_symbol("+"), Some(Operation::Add));
        assert_eq!(Operation::from_symbol("-"), Some(Operation::Subtract));
        assert_eq!(Operation::from_symbol("*"), Some(Operation::Multiply));
        assert_eq!(Operation::from_symbol("/"), Some(Operation::Divide));
        assert_eq!(Operation::from_symbol("%"), None);
    }
}
