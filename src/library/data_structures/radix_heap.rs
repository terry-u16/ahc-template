/// [`RadixHeap`] のキーと非空バケットのビット集合に使う符号なし整数。
pub trait RadixHeapKey: Copy + Ord {
    const BITS: usize;
    const ZERO: Self;

    /// last と異なる最上位ビットの位置（1始まり）。等しければ0。
    fn bucket_index(self, last: Self) -> usize;

    /// バケット i（1始まり）を非空として記録する。
    fn mark(&mut self, i: usize);

    /// 記録した最小のバケット番号を取り除いて返す。空なら None。
    fn take_first(&mut self) -> Option<usize>;
}

macro_rules! impl_radix_heap_key {
    ($($t:ty),*) => {
        $(
            impl RadixHeapKey for $t {
                const BITS: usize = <$t>::BITS as usize;
                const ZERO: Self = 0;

                #[inline]
                fn bucket_index(self, last: Self) -> usize {
                    (<$t>::BITS - (self ^ last).leading_zeros()) as usize
                }

                #[inline]
                fn mark(&mut self, i: usize) {
                    *self |= 1 << (i - 1);
                }

                #[inline]
                fn take_first(&mut self) -> Option<usize> {
                    if *self == 0 {
                        return None;
                    }
                    let i = self.trailing_zeros() as usize + 1;
                    *self &= *self - 1;
                    Some(i)
                }
            }
        )*
    };
}

impl_radix_heap_key!(u8, u16, u32, u64, u128, usize);

/// 非負整数をキーとする最小値優先キュー。非負辺重みのダイクストラ法などに使える。
///
/// 最後に取り出したキー以上のキーのみ追加できる。空になってもこの制約は残る。
/// 同じキーの要素は後から追加した順に取り出す。値 `T` に順序は不要。
/// キーのビット幅を W とすると、push は償却 O(1)、pop は償却 O(W)。
///
/// 第1型引数は値の型、第2型引数はキーの型（デフォルトは `u32`）。
/// キーには `u8`, `u16`, `u32`, `u64`, `u128`, `usize` が使える。
///
/// ```
/// use crate::library::data_structures::RadixHeap;
///
/// // キーが u32、値が usize
/// let mut heap = RadixHeap::<usize>::new();
/// heap.push(10, 0);
/// heap.push(5, 1);
/// assert_eq!(heap.pop(), Some((5, 1)));
///
/// // 第2型引数でキーを u64 に変更する
/// let mut heap = RadixHeap::<usize, u64>::new();
/// heap.push(1_000_000_000_000, 0);
/// assert_eq!(heap.pop(), Some((1_000_000_000_000, 0)));
/// ```
pub struct RadixHeap<T, K = u32> {
    buckets: Vec<Vec<(K, T)>>,
    last: K,
    len: usize,
    // ビット i はバケット i + 1 が非空のときに立つ。バケット0は直接調べる。
    flags: K,
}

impl<T, K: RadixHeapKey> Default for RadixHeap<T, K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, K: RadixHeapKey> RadixHeap<T, K> {
    pub fn new() -> Self {
        Self {
            buckets: (0..=K::BITS).map(|_| Vec::new()).collect(),
            last: K::ZERO,
            len: 0,
            flags: K::ZERO,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 確保済みの容量を維持したまま全要素を削除し、キーの下限を0に戻す。
    pub fn clear(&mut self) {
        self.buckets[0].clear();
        while let Some(i) = self.flags.take_first() {
            self.buckets[i].clear();
        }
        self.last = K::ZERO;
        self.len = 0;
    }

    /// 最後に取り出したキー以上のキーで要素を追加する。違反はデバッグ時に検出する。
    #[inline]
    pub fn push(&mut self, key: K, value: T) {
        debug_assert!(key >= self.last);
        let i = key.bucket_index(self.last);
        self.buckets[i].push((key, value));
        if i != 0 {
            self.flags.mark(i);
        }
        self.len += 1;
    }

    /// キーが最小の要素を取り出す。空なら None を返す。
    #[inline]
    pub fn pop(&mut self) -> Option<(K, T)> {
        if self.buckets[0].is_empty() {
            let i = self.flags.take_first()?;
            // 同じバケット内では下位 i - 1 ビットを除いて一致し、再分配先は必ず i 未満。
            let (lower, rest) = self.buckets.split_at_mut(i);
            let bucket = &mut rest[0];
            self.last = bucket.iter().map(|&(key, _)| key).min().unwrap();
            for (key, value) in bucket.drain(..) {
                let j = key.bucket_index(self.last);
                lower[j].push((key, value));
                if j != 0 {
                    self.flags.mark(j);
                }
            }
        }
        self.len -= 1;
        self.buckets[0].pop()
    }
}
