pub fn f() -> &'static str { "{" }

#[cfg(test)]
mod tests {
    const X: &str = "}";
    const Y: f64 = 0.069;
}

pub fn g() -> i64 { 3 }
