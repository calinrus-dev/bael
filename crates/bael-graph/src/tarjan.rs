use bael_model::{GraphNode, RepoPath};

/// Find all dependency cycles (strongly connected components of size >= 2)
/// using Tarjan's algorithm and return them in deterministic sorted order.
pub(crate) fn find_cycles(nodes: &[GraphNode], adj: &[Vec<usize>]) -> Vec<Vec<RepoPath>> {
    let n = nodes.len();
    let mut state = TarjanState {
        index_counter: 0,
        indices: vec![None; n],
        lowlink: vec![0; n],
        on_stack: vec![false; n],
        stack: Vec::new(),
        sccs: Vec::new(),
    };

    for v in 0..n {
        if state.indices[v].is_none() {
            strongconnect(v, adj, &mut state);
        }
    }

    let mut cycles: Vec<Vec<RepoPath>> = state
        .sccs
        .into_iter()
        .filter(|scc| scc.len() >= 2)
        .map(|scc| {
            let mut cycle: Vec<RepoPath> = scc.into_iter().map(|i| nodes[i].path.clone()).collect();
            cycle.sort();
            cycle
        })
        .collect();

    cycles.sort();
    cycles
}

struct TarjanState {
    index_counter: usize,
    indices: Vec<Option<usize>>,
    lowlink: Vec<usize>,
    on_stack: Vec<bool>,
    stack: Vec<usize>,
    sccs: Vec<Vec<usize>>,
}

fn strongconnect(v: usize, adj: &[Vec<usize>], state: &mut TarjanState) {
    let v_idx = state.index_counter;
    state.index_counter += 1;
    state.indices[v] = Some(v_idx);
    state.lowlink[v] = v_idx;
    state.stack.push(v);
    state.on_stack[v] = true;

    for &w in &adj[v] {
        if state.indices[w].is_none() {
            strongconnect(w, adj, state);
            state.lowlink[v] = state.lowlink[v].min(state.lowlink[w]);
        } else if state.on_stack[w]
            && let Some(w_idx) = state.indices[w]
        {
            state.lowlink[v] = state.lowlink[v].min(w_idx);
        }
    }

    if state.lowlink[v] == v_idx {
        let mut scc = Vec::new();
        while let Some(w) = state.stack.pop() {
            state.on_stack[w] = false;
            scc.push(w);
            if w == v {
                break;
            }
        }
        state.sccs.push(scc);
    }
}
