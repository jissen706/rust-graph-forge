use std::collections::HashMap;

#[derive(Debug)]
pub struct Graph {
    nodes: HashMap<NodeId, Node>,
    next_id: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId {
    id: usize,
}

#[derive(Debug)]
struct Node {
    value: String,
    neighbors: Vec<NodeId>,
}

// ^^^ Feel free to add your own structs as well ^^^

// This is called an "impl block", which implements functions associated with the `Graph` type.
// Within here you will see the `self` keyword, which refers to an implicit first argument.
// - e.g. calling `my_graph.get(id)` is equivalent to `Graph::get(&my_graph, id)`
#[allow(unused_variables)]
impl Graph {
    /// Constructs a new  graph. To call this function use `Graph::new()`.
    pub fn new() -> Graph {
        Graph {
            nodes: HashMap::new(),
            next_id: 0,
        }
    }

    /// Adds a node to the graph with the given value, returning a unique id
    pub fn add(self: &mut Graph, value: String) -> NodeId {
        let id = NodeId { id: self.next_id };

        self.next_id += 1;

        let node = Node {
            value,
            neighbors: Vec::new(),
        };

        self.nodes.insert(id, node);

        id
    }

    /// Returns true if the graph contains the given id
    pub fn contains(self: &Graph, id: NodeId) -> bool {
        self.nodes.contains_key(&id)
    }

    /// Removes a node from the graph, as well as any edges associated with it
    pub fn remove(self: &mut Graph, id: NodeId) {
        self.nodes.remove(&id).expect("invalid NodeId");

        for node in self.nodes.values_mut() {
            node.neighbors.retain(|neighbor| *neighbor != id);
        }
    }

    /// Immutably borrows the value stored in a node
    pub fn value(self: &Graph, id: NodeId) -> &String {
        &self.nodes.get(&id).expect("invalid NodeId").value
    }

    /// Mutably borrows the value stored in a node
    pub fn value_mut(self: &mut Graph, id: NodeId) -> &mut String {
        &mut self.nodes.get_mut(&id).expect("invalid NodeId").value
    }

    /// Adds a directed edge from the `from` node to the `to` node (if it doesn't exist)
    pub fn connect(self: &mut Graph, from: NodeId, to: NodeId) {
        if !self.contains(from) || !self.contains(to) {
            panic!("invalid NodeId");
        }

        let from_node = self.nodes.get_mut(&from).expect("invalid NodeId");

        if !from_node.neighbors.contains(&to) {
            from_node.neighbors.push(to);
        }
    }

    /// Removes a directed edge from the `from` node to the `to` node (if it exists)
    pub fn disconnect(self: &mut Graph, from: NodeId, to: NodeId) {
        if !self.contains(from) || !self.contains(to) {
            panic!("invalid NodeId");
        }

        let from_node = self.nodes.get_mut(&from).expect("invalid NodeId");

        from_node.neighbors.retain(|neighbor| *neighbor != to);
    }

    /// Returns a list of (valid) node ids present in the graph
    pub fn ids(self: &Graph) -> Vec<NodeId> {
        self.nodes.keys().copied().collect()
    }

    /// Returns the list of (out) neighbors of a node
    pub fn neighbors(self: &Graph, id: NodeId) -> Vec<NodeId> {
        self.nodes
            .get(&id)
            .expect("invalid NodeId")
            .neighbors
            .clone()
    }
}
