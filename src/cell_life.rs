use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ZNode(pub isize, pub isize, pub isize, pub isize);

#[derive(Clone, Debug, Default)]
pub struct Mem {
    pub nodes: HashMap<isize, (ZNode, isize)>,
    pub indices: HashMap<ZNode, isize>,
}

#[derive(Clone, Default, Debug)]
pub struct Life {
    pub size: isize,
    pub origin: (isize, isize),
    pub index: isize,
    pub memory: Mem,
}

pub const ZORDER: [(isize, isize); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

pub fn next_life(alive: isize, neighbors: isize) -> isize {
    match (alive, neighbors) {
        (0, 3) | (1, 2) | (1, 3) => 1,
        _ => 0,
    }
}

pub fn pack4(a: isize, b: isize, c: isize, d: isize) -> isize {
    a + 2 * b + 4 * c + 8 * d
}

pub fn unpack4(n: isize) -> ZNode {
    let bit = |k: isize| (n.div_euclid(k)).rem_euclid(2);
    ZNode(bit(1), bit(2), bit(4), bit(8))
}

pub fn base(a: isize, b: isize, c: isize, d: isize) -> isize {
    let ZNode(a0, a1, a2, a3) = unpack4(a);
    let ZNode(b0, b1, b2, b3) = unpack4(b);
    let ZNode(c0, c1, c2, c3) = unpack4(c);
    let ZNode(d0, d1, d2, d3) = unpack4(d);

    let nw = next_life(a3, a0 + a1 + b0 + a2 + b2 + c0 + c1 + d0);
    let ne = next_life(b2, a1 + b0 + b1 + a3 + b3 + c1 + d0 + d1);
    let sw = next_life(c1, a2 + a3 + b2 + c0 + d0 + c2 + c3 + d2);
    let se = next_life(d0, a3 + b2 + b3 + c1 + d1 + c3 + d2 + d3);
    pack4(nw, ne, sw, se)
}

pub fn init_mem() -> Mem {
    Mem::default()
}

pub fn intern(mem: &mut Mem, node: ZNode, future: isize) -> isize {
    if let Some(&index) = mem.indices.get(&node) {
        return index;
    }

    let index = mem.nodes.len() as isize + 16;
    mem.nodes.insert(index, (node, future));
    mem.indices.insert(node, index);
    index
}

pub fn recall(mem: &Mem, index: isize) -> (ZNode, isize) {
    if index == 0 {
        (ZNode(0, 0, 0, 0), 0)
    } else {
        *mem.nodes
            .get(&index)
            .expect("recall called with an unknown node index")
    }
}


pub fn reduce3x3<F, G>(mem: &mut Mem, mut f: F, mut g: G, x: [isize; 9]) -> isize
where
    F: FnMut(&mut Mem, isize, isize, isize, isize) -> isize,
    G: FnMut(&mut Mem, isize, isize, isize, isize) -> isize,
{
    let [x0, x1, x2, x3, x4, x5, x6, x7, x8] = x;
    let y0 = f(mem, x0, x1, x3, x4);
    let y1 = f(mem, x1, x2, x4, x5);
    let y2 = f(mem, x3, x4, x6, x7);
    let y3 = f(mem, x4, x5, x7, x8);
    g(mem, y0, y1, y2, y3)
}

pub fn gosper(mem: &mut Mem, n: isize, a: isize, b: isize, c: isize, d: isize) -> isize {
    if n == 0 {
        return base(a, b, c, d);
    }

    let (ZNode(_, a1, a2, a3), x0) = recall(mem, a);
    let (ZNode(b0, _, b2, b3), x2) = recall(mem, b);
    let (ZNode(c0, c1, _, c3), x6) = recall(mem, c);
    let (ZNode(d0, d1, d2, _), x8) = recall(mem, d);

    let rec = |mem: &mut Mem, a, b, c, d| {
        let index = memo(mem, n, a, b, c, d);
        let (_, future) = recall(mem, index);
        future
    };

    let x1 = rec(mem,  a1, b0, a3, b2);
    let x3 = rec(mem,  a2, a3, c0, c1);
    let x4 = rec(mem,  a3, b2, c1, d0);
    let x5 = rec(mem,  b2, b3, d0, d1);
    let x7 = rec(mem,  c1, d0, c3, d2);

    reduce3x3(
        mem,
        rec,
        |mem, a, b, c, d| memo(mem, n, a, b, c, d),
        [x0, x1, x2, x3, x4, x5, x6, x7, x8],
    )
}

pub fn memo(mem: &mut Mem, n: isize, a: isize, b: isize, c: isize, d: isize) -> isize {
    if a == 0 && b == 0 && c == 0 && d == 0 {
        return 0;
    }

    if n == 0 {
        return pack4(a, b, c, d);
    }

    let node = ZNode(a, b, c, d);
    if let Some(index) = mem.indices.get(&node) {
        return *index;
    }

    let future = gosper(mem, n - 1, a, b, c, d);
    intern(mem, node, future)
}

fn pow2(n: isize) -> isize {
    2isize.pow(n as u32)
}

pub fn enliven(points: &[(isize, isize)]) -> Life {
    if points.is_empty() {
        return Life {
            size: 0,
            origin: (0, 0),
            index: 0,
            memory: init_mem(),
        };
    }

    let xmin = points.iter().map(|(x, _)| *x).min().unwrap();
    let ymin = points.iter().map(|(_, y)| *y).min().unwrap();
    let xmax = points.iter().map(|(x, _)| *x).max().unwrap();
    let ymax = points.iter().map(|(_, y)| *y).max().unwrap();
    let extent = (ymax - ymin).max(xmax - xmin) + 1;
    let mut level = 0;
    while pow2(level) < extent {
        level += 1;
    }
    let size = (level - 1).max(0);
    let mut memory = init_mem();
    let index = encode(&mut memory, points, size, (xmin, ymin), xmax, ymax);

    Life {
        size: size,
        origin: (xmin, ymin),
        index: index,
        memory: memory,
    }
}

fn encode(
    mem: &mut Mem,
    points: &[(isize, isize)],
    n: isize,
    origin: (isize, isize),
    xmax: isize,
    ymax: isize,
) -> isize {
    let (ox, oy) = origin;
    if ox > xmax || oy > ymax {
        return 0;
    }

    let mut quadrants = [0; 4];
    for (i, (dx, dy)) in ZORDER.iter().enumerate() {
        quadrants[i] = if n == 0 {
            if points.contains(&(ox + dx, oy + dy)) {
                1
            } else {
                0
            }
        } else {
            let p = pow2(n);
            encode(
                mem,
                points,
                n - 1,
                (ox + dx * p, oy + dy * p),
                xmax,
                ymax,
            )
        };
    }
    memo(
        mem,
        n,
        quadrants[0],
        quadrants[1],
        quadrants[2],
        quadrants[3],
    )
}

pub fn visit(mem: &Mem, index: isize) -> ZNode {
    if index < 16 {
        unpack4(index)
    } else {
        recall(mem, index).0
    }
}

pub fn points(life: &Life) -> Vec<(isize, isize)> {
    let mut result = Vec::new();
    collect_points(
        &life.memory,
        life.size,
        life.origin,
        life.index,
        &mut result,
    );
    result
}

fn collect_points(
    mem: &Mem,
    n: isize,
    origin: (isize, isize),
    index: isize,
    result: &mut Vec<(isize, isize)>,
) {
    if index == 0 {
        return;
    }

    let ZNode(a, b, c, d) = visit(mem, index);
    let (x, y) = origin;
    let cells = [a, b, c, d];
    for (cell, (dx, dy)) in cells.into_iter().zip(ZORDER) {
        if n == 0 {
            if cell != 0 {
                result.push((x + dx, y + dy));
            }
        } else {
            let extent = pow2(n);
            collect_points(
                mem,
                n - 1,
                (x + extent * dx, y + extent * dy),
                cell,
                result,
            );
        }
    }
}

pub fn pad(life: &Life) -> Life {
    let n = life.size + 1;
    let p = pow2(life.size);
    let (index, memory) = {
        let mut memory = life.memory.clone();
        let index = reduce3x3(
            &mut memory,
            |mem, a, b, c, d| middle(mem, n, a, b, c, d),
            |mem, a, b, c, d| memo(mem, n, a, b, c, d),
            [0, 0, 0, 0, life.index, 0, 0, 0, 0],
        );
        (index, memory)
    };

    Life {
        size: n,
        origin: (life.origin.0 - p, life.origin.1 - p),
        index: index,
        memory: memory,
    }
}

pub fn middle(mem: &mut Mem, n: isize, a: isize, b: isize, c: isize, d: isize) -> isize {
    let ZNode(_, _, _, a3) = visit(mem, a);
    let ZNode(_, _, b2, _) = visit(mem, b);
    let ZNode(_, c1, _, _) = visit(mem, c);
    let ZNode(d0, _, _, _) = visit(mem, d);
    memo(mem, n - 1, a3, b2, c1, d0)
}

pub fn reduce4x4<T, U, F, G>(mem: &mut Mem, mut f: F, g: G, nodes: [isize; 4]) -> U
where
    F: FnMut(&mut Mem, isize, isize, isize, isize) -> T,
    G: FnOnce(&mut Mem, [T; 9]) -> U,
{
    let [a, b, c, d] = nodes;
    let ZNode(a0, a1, a2, a3) = visit(mem, a);
    let ZNode(b0, b1, b2, b3) = visit(mem, b);
    let ZNode(c0, c1, c2, c3) = visit(mem, c);
    let ZNode(d0, d1, d2, d3) = visit(mem, d);

    let results = [
        f(mem, a0, a1, a2, a3),
        f(mem, a1, b0, a3, b2),
        f(mem, b0, b1, b2, b3),
        f(mem, a2, a3, c0, c1),
        f(mem, a3, b2, c1, d0),
        f(mem, b2, b3, d0, d1),
        f(mem, c0, c1, c2, c3),
        f(mem, c1, d0, c3, d2),
        f(mem, d0, d1, d2, d3),
    ];
    g(mem, results)
}

pub fn baby(k: isize, life: &Life) -> Life {
    let size = life.size - 1;
    let mut memory = life.memory.clone();
    let ZNode(a, b, c, d) = visit(&memory, life.index);
    let index = baby_go(&mut memory, k, size, a, b, c, d);

    Life {
        size: size,
        origin: (
            life.origin.0 + pow2(size),
            life.origin.1 + pow2(size),
        ),
        index: index,
        memory: memory,
    }
}

fn baby_go(mem: &mut Mem, k: isize, n: isize, a: isize, b: isize, c: isize, d: isize) -> isize {
    if a == 0 && b == 0 && c == 0 && d == 0 {
        return 0;
    }
    if n <= k {
        let index = memo(mem, n + 1, a, b, c, d);
        return recall(mem, index).1;
    }

    reduce4x4(
        mem,
        |mem, a, b, c, d| middle(mem, n, a, b, c, d),
        |mem, cells| {
            reduce3x3(
                mem,
                |mem, a, b, c, d| baby_go(mem, k, n - 1, a, b, c, d),
                |mem, a, b, c, d| memo(mem, n, a, b, c, d),
                cells,
            )
        },
        [a, b, c, d],
    )
}

pub fn shrink(life: &Life) -> Life {
    let mut memory = life.memory.clone();
    let (size, origin, index) = shrink_go(
        &mut memory,
        life.size,
        life.origin,
        life.index,
    );
    Life {
        size: size,
        origin: origin,
        index: index,
        memory: memory,
    }
}

fn shrink_go(
    mem: &mut Mem,
    n: isize,
    origin: (isize, isize),
    index: isize,
) -> (isize, (isize, isize), isize) {
    if n == 0 {
        return (0, origin, index);
    }

    let ZNode(a, b, c, d) = visit(mem, index);
    reduce4x4(
        mem,
        |_, a, b, c, d| ZNode(a, b, c, d),
        |mem, cells| {
            let [x0, _, x2, 
                 _,  _, _, 
                 x6, _, x8] = cells;
            let corner_sum = znode_sum(x0) + znode_sum(x2) + znode_sum(x6) + znode_sum(x8);
            if let Some((i, node)) = cells
                .into_iter()
                .enumerate()
                .find(|(_, node)| corner_sum == znode_sum(*node))
            {
                let (y, x) = (i / 3, i % 3);
                let next_origin = (
                    origin.0 + x as isize * pow2(n - 1),
                    origin.1 + y as isize * pow2(n - 1),
                );
                let ZNode(a, b, c, d) = node;
                let next_index = memo(mem, n - 1, a, b, c, d);
                shrink_go(mem, n - 1, next_origin, next_index)
            } else {
                (n, origin, index)
            }
        },
        [a, b, c, d],
    )
}

fn znode_sum(node: ZNode) -> isize {
    node.0 + node.1 + node.2 + node.3
}

pub fn run(k: isize, life: &Life) -> Life {
    let pads = (k + 1 - life.size).max(2);
    let mut padded = life.clone();
    for _ in 0..pads {
        padded = pad(&padded);
    }
    shrink(&baby(k, &padded))
}
