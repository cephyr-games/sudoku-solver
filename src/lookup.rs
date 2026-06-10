pub const fn rcb_of(i: usize) -> (usize, usize, usize) {
    (row_of(i), col_of(i), box_of(i))
}
pub const fn row_of(i: usize) -> usize {
    i / 9
}
pub const fn col_of(i: usize) -> usize {
    i % 9
}
pub const fn box_of(i: usize) -> usize {
    let row = row_of(i);
    let col = col_of(i);
    (row / 3) * 3 + (col / 3)
}
// For every index, give the indices that cannot have the same digit.
pub const PEERS: [[usize; 20]; 81] = {
    let mut result = [[0; 20]; 81];
    let mut next = [0; 81];
    let mut i = 0;
    while i < 81 {
        let (r, c, b) = rcb_of(i);
        let mut j = 0;
        while j < 9 {
            let row_peer = j + 9 * r;
            let column_peer = j * 9 + c;
            let box_origin = (b % 3) * 3 + (b / 3) * 27;
            let box_peer = box_origin + (j % 3) + (j / 3) * 9;
            if row_peer != i {
                result[i][next[i]] = row_peer;
                next[i] += 1;
            }
            if column_peer != i {
                result[i][next[i]] = column_peer;
                next[i] += 1;
            }
            if box_peer != i && (row_of(box_peer) != r) && (col_of(box_peer) != c) {
                result[i][next[i]] = box_peer;
                next[i] += 1;
            }
            j += 1;
        }
        i += 1;
    }
    result
};
pub struct BoxRowPeer {
    pub in_box_not_row: [usize; 6],
    pub in_row_not_box: [usize; 6],
}
impl BoxRowPeer {
    pub const EMPTY: BoxRowPeer = BoxRowPeer {
        in_box_not_row: [0; 6],
        in_row_not_box: [0; 6],
    };
}
pub const BOX_ROW_PEERS: [BoxRowPeer; 27] = {
    let mut result = [BoxRowPeer::EMPTY; 27];
    let mut next = [(0, 0); 27];
    let mut i = 0;
    while i < 27 {
        let r = row_of(i * 3);
        let b = box_of(i * 3);
        let mut j = 0;
        while j < 9 {
            let row_peer = j + 9 * r;
            let box_origin = (b % 3) * 3 + (b / 3) * 27;
            let box_peer = box_origin + (j % 3) + (j / 3) * 9;
            if box_of(row_peer) != b {
                result[i].in_row_not_box[next[i].0] = row_peer;
                next[i].0 += 1;
            }
            if row_of(box_peer) != r {
                result[i].in_box_not_row[next[i].1] = box_peer;
                next[i].1 += 1;
            }
            j += 1;
        }
        i += 1;
    }
    result
};
pub struct BoxColPeer {
    pub in_box_not_col: [usize; 6],
    pub in_col_not_box: [usize; 6],
}
impl BoxColPeer {
    pub const EMPTY: BoxColPeer = BoxColPeer {
        in_box_not_col: [0; 6],
        in_col_not_box: [0; 6],
    };
}
pub const BOX_COL_PEERS: [BoxColPeer; 27] = {
    let mut result = [BoxColPeer::EMPTY; 27];
    let mut next = [(0, 0); 27];
    let mut i = 0;
    while i < 27 {
        let c = col_of(i % 9 + (i / 9) * 27);
        let b = box_of(i % 9 + (i / 9) * 27);
        let mut j = 0;
        while j < 9 {
            let col_peer = j * 9 + c;
            let box_origin = (b % 3) * 3 + (b / 3) * 27;
            let box_peer = box_origin + (j % 3) + (j / 3) * 9;
            if box_of(col_peer) != b {
                result[i].in_col_not_box[next[i].0] = col_peer;
                next[i].0 += 1;
            }
            if col_of(box_peer) != c {
                result[i].in_box_not_col[next[i].1] = box_peer;
                next[i].1 += 1;
            }
            j += 1;
        }
        i += 1;
    }
    result
};
