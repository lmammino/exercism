pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let n = size as usize;
    let mut matrix = vec![vec![0u32; n]; n];

    // Directions: right, down, left, up (clockwise turn order)
    let directions: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut dir = 0;
    let (mut x, mut y) = (0isize, 0isize);

    for i in 1..=(n * n) {
        matrix[y as usize][x as usize] = i as u32;

        let (dx, dy) = directions[dir];
        let (nx, ny) = (x + dx, y + dy);

        // Turn clockwise if the next cell is out of bounds or already filled
        if nx < 0
            || nx >= n as isize
            || ny < 0
            || ny >= n as isize
            || matrix[ny as usize][nx as usize] != 0
        {
            dir = (dir + 1) % 4;
            let (dx, dy) = directions[dir];
            x += dx;
            y += dy;
        } else {
            x = nx;
            y = ny;
        }
    }

    matrix
}
