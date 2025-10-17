use rand::Rng;

pub const BUCKET_SIZE: usize = 4;
pub type Fingerprint = u16;

#[derive(Clone, Copy)]
pub struct Bucket {
    pub(crate) entries: [Option<Fingerprint>; BUCKET_SIZE]
}

impl Bucket {
    pub fn new() -> Self {
        Self {
            entries: [None; BUCKET_SIZE]
        }
    }

    pub fn contains(&self, fingerprint: Fingerprint) -> bool {
        return self.entries.contains(&Some(fingerprint));
    }

    pub fn insert(&mut self, fingerprint: Fingerprint) -> bool {
        for entry in self.entries.iter_mut() {
            if entry.is_none() {
                *entry = Some(fingerprint);
                return true;
            }
        }
        return false;
    }

    pub fn remove(&mut self, fingerprint: Fingerprint) -> bool {
        for entry in self.entries.iter_mut() {
            if *entry == Some(fingerprint) {
                *entry = None;
                return true;
            }
        }
        return false;
    }

    pub fn swap<R: Rng>(&mut self, fingerprint: &mut Fingerprint, rng: &mut R){
        let index = rng.gen_range(0..BUCKET_SIZE);

        let kicked = std::mem::replace(
            &mut self.entries[index],
            Some(*fingerprint)
        );

        *fingerprint = kicked.unwrap();
    }
}