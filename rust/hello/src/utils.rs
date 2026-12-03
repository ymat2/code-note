pub fn count_prime_number(n: i64) -> i64 {
  let mut cnt = 0;
  for i in 1..=n {
    if is_prime(i) {
      cnt = cnt + 1;
    }
  }
  return cnt;
}

fn is_prime(n: i64) -> bool {
  let mut bool_ = true;
  for i in 2..n {
    if n % i == 0 {
      bool_ = false;
      break;
    }
  }
  return bool_;
}
