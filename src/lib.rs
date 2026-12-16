use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

const DEFAULT_MAX_SIZE: u64 = 256;

pub struct Hashmap<T, V> {
    curr_size: usize,
    arr: [Option<KeyValue<T, V>>; DEFAULT_MAX_SIZE as usize],
}

pub struct KeyValue<T, V> {
    key: T,
    value: V,
    next: Option<Box<KeyValue<T, V>>>,
}

impl<T: Clone + Hash + PartialEq, V: Clone> Hashmap<T, V> {
    pub fn new() -> Self {
        Self {
            curr_size: 0,
            arr: std::array::from_fn(|_| None),
        }
    }

    pub fn put(&mut self, key: T, val: V) -> Option<V> {
        let position = (hash_key(key.clone()) % DEFAULT_MAX_SIZE) as usize;

        match self.arr[position].as_mut() {
            Some(first) => Self::update_or_link_new_val(first, key, val),
            None => {
                self.arr[position] = Some(KeyValue::new(key, val));
                self.curr_size += 1;
                None
            }
        }
    }

    fn update_or_link_new_val(&mut self, key: T, val: V, position: usize) -> Option<V>
       // traverse linked list until either find value (update)
       // or stick a new value on the end

       // can safely unwrap as we've already checked this pos exists
       let key_val = self.arr[position].as_mut().unwrap();
       if key_val.key == key {
            let old_val = key_val.value;
            key_val.value = val;
            //return the old val
            return Some(Old_val);
        }

       let mut current = key_val;
       while current.next.is_some() {
          let node = current.next.as_mut().unwrap();

          if node.key == key {
              //update the value
              let old_val = node.value;
              node.value = val;
              return Some(old_val);
          }
          current = node;
       }

       //append the new val to the end of the LL
       let new_key_val = KeyValue::new(key, val);

       current.next = Some(Box::new(new_key_val));
       self.curr_size += 1;

       None
}

impl<T, V> Default for Hashmap<T, V>
where
    T: Clone + Hash + PartialEq,
    V: Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, V> KeyValue<T, V> {
    pub fn new(key: T, value: V) -> KeyValue<T, V> {
        KeyValue {
            key,
            value,
            next: None,
        }
    }
}

fn hash_key<T: Hash>(key: T) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

