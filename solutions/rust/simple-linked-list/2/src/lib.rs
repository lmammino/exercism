struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    pub fn with_next(value: T, next: Option<Box<Node<T>>>) -> Self {
        Self { value, next }
    }
}

pub struct SimpleLinkedList<T> {
    head: Option<Box<Node<T>>>,
}

impl<T> SimpleLinkedList<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn len(&self) -> usize {
        match &self.head {
            None => 0,
            Some(node) => {
                let mut nodes = 1;
                let mut current_node = &node.next;
                while let Some(node) = current_node {
                    nodes += 1;
                    current_node = &node.next;
                }
                nodes
            }
        }
    }

    pub fn push(&mut self, element: T) {
        let old_head = self.head.take();
        let new_node = Box::new(Node::with_next(element, old_head));
        self.head = Some(new_node);
    }

    pub fn pop(&mut self) -> Option<T> {
        let head = self.head.take()?;
        let Node { value, next } = *head; // destructuring the Box
        self.head = next;
        Some(value)
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|b| &b.value)
    }

    #[must_use]
    pub fn rev(self) -> SimpleLinkedList<T> {
        let mut old = self;
        let mut new = SimpleLinkedList::new();
        while let Some(val) = old.pop() {
            new.push(val);
        }
        new
    }
}

impl<T> FromIterator<T> for SimpleLinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = SimpleLinkedList::new();
        for v in iter {
            list.push(v);
        }
        list
    }
}

// In general, it would be preferable to implement IntoIterator for SimpleLinkedList<T>
// instead of implementing an explicit conversion to a vector. This is because, together,
// FromIterator and IntoIterator enable conversion between arbitrary collections.
//
// The reason this exercise's API includes an explicit conversion to Vec<T> instead
// of IntoIterator is that implementing that interface is fairly complicated, and
// demands more of the student than we expect at this point in the track.
//
// Please note that the "front" of the linked list should correspond to the "back"
// of the vector as far as the tests are concerned.

impl<T> From<SimpleLinkedList<T>> for Vec<T> {
    fn from(mut linked_list: SimpleLinkedList<T>) -> Vec<T> {
        let mut v = vec![];
        while let Some(value) = linked_list.pop() {
            v.push(value);
        }
        v.reverse();
        v
    }
}

impl<T> Default for SimpleLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}
