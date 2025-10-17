use crate::bucket::{Bucket, Fingerprint, BUCKET_SIZE};
use std::hash::{Hash, Hasher};
use rand::Rng;
pub struct CuckooFilter<H: Hasher + Default> {
    buckets: Vec<Bucket>,
    num_items: usize,
    max_kicks: usize,
    hasher: H
}

impl<H: Hasher + Default> CuckooFilter<H> {
    pub fn with_capacity(capacity: usize) -> Self {
        let required_buckets = (capacity as f64 / BUCKET_SIZE as f64 / 0.95 ).ceil() as usize;
        let num_buckets = required_buckets.next_power_of_two();

        Self {
            buckets: vec![Bucket::new(); num_buckets],
            num_items: 0,
            max_kicks: 500,
            hasher: H::default()
        }
    }

    pub fn get_fingerprint_and_indices<T: Hash>(&self, item: &T) -> (Fingerprint, usize, usize) {
        let mut hasher = H::default();
        item.hash(&mut hasher);
        let hash = hasher.finish();

        let mut f = (hash & 0xFFFF) as Fingerprint;
        if f==0 {
            f = 1;
        }
        let i1 = (hash >> 16) as usize & (self.buckets.len() - 1);

        let mut fingerprint_hasher = H::default();
        f.hash(&mut fingerprint_hasher);
        let fingerprint_hash = fingerprint_hasher.finish();
        
        let i2 = (i1 ^ fingerprint_hash as usize) & (self.buckets.len() - 1);

        (f, i1, i2)
    }

    pub fn contains<T: Hash>(&self, item: &T) -> bool {
        let (f, i1, i2) = self.get_fingerprint_and_indices(item);

        return self.buckets[i1].contains(f) || self.buckets[i2].contains(f);
    }

    pub fn insert<T: Hash>(&mut self, item: &T) {
        let (mut f, i1, i2) = self.get_fingerprint_and_indices(item);

        if self.buckets[i1].insert(f) {
            self.num_items += 1;
            return;
        }
        if self.buckets[i2].insert(f) {
            self.num_items += 1;
            return;
        }

        let mut rng = rand::thread_rng();
        let mut i = if rng.gen_bool(0.5) { i1 } else { i2 };

        for _ in 0..self.max_kicks {
            self.buckets[i].swap(&mut f, &mut rng);

            let mut fp_hasher = H::default();
            f.hash(&mut fp_hasher);
            let f_hash = fp_hasher.finish();
            i = (i ^ f_hash as usize) & (self.buckets.len() - 1);

            if self.buckets[i].insert(f) {
                self.num_items += 1;
                return;
            }
        }

        println!("Failed to insert item after {} kicks", self.max_kicks);
    }

    pub fn delete<T: Hash>(&mut self, item: &T) -> bool {
        let (f, i1, i2) = self.get_fingerprint_and_indices(item);

        if self.buckets[i1].remove(f) || self.buckets[i2].remove(f) {
            self.num_items -= 1;
            return true;
        }
        false
    }

}