use std::hash::DefaultHasher;
use cuckoo_filter::filter::CuckooFilter;

fn main() {
    let mut filter: CuckooFilter<DefaultHasher> = CuckooFilter::with_capacity(1000);
    
    let item1 = "Alice";
    let item2 = "Bob";

    filter.insert(&item1);
    filter.insert(&item2);

    println!("Does the filter contain '{}'? {}", item1, filter.contains(&item1));
    println!("Does the filter contain '{}'? {}", item2, filter.contains(&item2));

    filter.delete(&item1);
    println!("Does the filter contain '{}'? {}", item1, filter.contains(&item1));

}
