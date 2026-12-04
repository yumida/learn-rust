// 09 - Associated types + const generics
trait Container {
    type Item;

    fn len(&self) -> usize;
    fn get(&self, index: usize) -> Option<&Self::Item>;
}

impl<T> Container for Vec<T> {
    type Item = T;

    fn len(&self) -> usize {
        Vec::len(self)
    }

    fn get(&self, index: usize) -> Option<&T> {
        self.as_slice().get(index)
    }
}

struct Fixed<T, const N: usize> {
    data: [T; N],
}

impl<T: Copy, const N: usize> Container for Fixed<T, N> {
    type Item = T;

    fn len(&self) -> usize {
        self.data.len()
    }

    fn get(&self, index: usize) -> Option<&T> {
        self.data.get(index)
    }
}

fn first<C: Container>(collection: &C) -> Option<&C::Item> {
    collection.get(0)
}

fn main() {
    let values = vec![10, 20, 30];
    println!("vec   len = {}, first = {:?}", values.len(), first(&values));

    let fixed = Fixed { data: [1, 2, 3, 4] };
    println!(
        "fixed len = {}, first = {:?}",
        fixed.len(),
        first(&fixed)
    );
}
