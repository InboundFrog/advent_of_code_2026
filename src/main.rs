use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};

type KSelectFn = fn(&HashMap<u32, u32>, usize) -> Vec<u32>;

fn main() {
    let input_path = args().nth(1).expect("You must specify the inputs file");
    let file = File::open(input_path).expect("Unable to open inputs file");
    let inventory_ids: Vec<u32> = BufReader::new(file)
        .lines()
        .map(|line| line.expect("Unable to read the inputs fully"))
        .map(|line| line.trim().parse::<u32>().expect("Non-numeric input found"))
        .collect();

    let inv_id_product = product_of_select_k_ids(&inventory_ids, 3, top_k);
    println!("The product of the top 3 inventory IDs: {}", inv_id_product);

    let inv_id_product = product_of_select_k_ids(&inventory_ids, 3, bottom_k);
    println!("The product of the bottom 3 inventory IDs: {}", inv_id_product);
}

fn product_of_select_k_ids(inventory_ids: &[u32], k: usize, k_select_fn: KSelectFn) -> u64 {
    find_select_k_ids(inventory_ids, k, k_select_fn)
        .into_iter()
        .map(u64::from)
        .product()
}

fn find_select_k_ids(
    inventory_ids: &[u32],
    k: usize,
    k_select_fn: KSelectFn
) -> Vec<u32> {
    // If inventory_ids is empty, just bail out fast
    if inventory_ids.is_empty() {
        return vec![];
    }

    // Build a map of inventory ID counts
    let mut id_counts: HashMap<u32, u32> = HashMap::new();
    for &id in inventory_ids {
        *id_counts.entry(id).or_insert(0) += 1;
    }

    k_select_fn(&id_counts, k)
}

fn top_k(id_counts: &HashMap<u32, u32>, k: usize) -> Vec<u32> {
    // Use a heap with at most k + 1 entries, min-heap ordered, so we can retain just the
    // bottom k items
    let mut k_heap = BinaryHeap::with_capacity(k + 1);
    for (&id, &count) in id_counts {
        k_heap.push(Reverse((count, id)));

        if k_heap.len() > k {
            // Smallest item at the top, so drop it
            k_heap.pop();
        }
    }

    k_heap.into_iter().map(|Reverse((_, id))| id).collect()
}

fn bottom_k(id_counts: &HashMap<u32, u32>, k: usize) -> Vec<u32> {
    // Use a heap with at most k + 1 entries, max-heap ordered, so we can retain just the
    // bottom k items
    let mut k_heap = BinaryHeap::with_capacity(k + 1);
    for (&id, &count) in id_counts {
        k_heap.push((count, id));

        if k_heap.len() > k {
            // Smallest item at the top, so drop it
            k_heap.pop();
        }
    }

    k_heap.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_IDS: [u32; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn should_return_empty_top_n_list_for_empty_id_list() {
        let result = find_select_k_ids(&[], 3, top_k);

        assert!(result.is_empty());
    }

    #[test]
    fn should_return_up_to_top_n_items_if_there_arent_enough_ids_available() {
        let result = find_select_k_ids(&[1, 2, 1], 3, top_k);

        assert_eq!(result.len(), 2);
        assert!(result.contains(&1));
        assert!(result.contains(&2));
    }

    #[test]
    fn should_find_the_n_most_common_ids() {
        let result = find_select_k_ids(&SAMPLE_IDS, 3, top_k);

        assert_eq!(result.len(), 3);
        assert!(result.contains(&43));
        assert!(result.contains(&57));
        assert!(result.contains(&76));
    }

    #[test]
    fn should_reduce_top_n_ids_to_product_of_ids() {
        let result = product_of_select_k_ids(&SAMPLE_IDS, 3, top_k);

        assert_eq!(result, 186276u64);
    }
}
