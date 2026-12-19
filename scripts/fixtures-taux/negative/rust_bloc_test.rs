pub fn f() -> i64 { 2 }

#[cfg(test)]
mod tests {
    #[test]
    fn decimal_et_entier_autorises_en_test() {
        assert!(0.0690 > 0.0);
        assert_eq!(1188, 1188);
        let _ = "0,069";
    }
}

pub fn g() -> i64 { 3 }
