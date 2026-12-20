//! 計測用の区間タイマ (feature `prof` のときだけ有効。既定ビルドでは `prof!` は式そのもの)。
//! S5-BENCH の内訳 (`cargo run --release -p fj-search --features fj-core/prof --example bench_search -- prof`)。
//! 区間は入れ子可 (時間は包含)。スレッドローカル。

#[cfg(feature = "prof")]
mod imp {
    use std::cell::RefCell;
    use std::time::Instant;

    thread_local! {
        static T: RefCell<Vec<(&'static str, u64, u64)>> = const { RefCell::new(Vec::new()) };
    }

    pub struct Guard(&'static str, Instant);
    impl Drop for Guard {
        fn drop(&mut self) {
            let ns = self.1.elapsed().as_nanos() as u64;
            T.with(|t| {
                let mut t = t.borrow_mut();
                match t
                    .iter_mut()
                    .find(|x| std::ptr::eq(x.0, self.0) || x.0 == self.0)
                {
                    Some(x) => {
                        x.1 += 1;
                        x.2 += ns;
                    }
                    None => t.push((self.0, 1, ns)),
                }
            });
        }
    }
    #[inline]
    pub fn guard(name: &'static str) -> Guard {
        Guard(name, Instant::now())
    }
    /// (区間名, 回数, 合計 ns) を取り出してリセット。
    pub fn take() -> Vec<(&'static str, u64, u64)> {
        T.with(|t| std::mem::take(&mut *t.borrow_mut()))
    }
}

#[cfg(feature = "prof")]
pub use imp::{guard, take};

/// `prof!("名前", 式)`: feature `prof` なら区間を計測。
#[macro_export]
macro_rules! prof {
    ($name:expr, $e:expr) => {{
        #[cfg(feature = "prof")]
        let _g = $crate::prof::guard($name);
        $e
    }};
}
