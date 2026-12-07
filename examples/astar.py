"""A* on an invented 3×3 museum floor; None marks a closed exhibit."""
from heapq import heappush, heappop
from itertools import product


def moves(u):
    row, col = divmod(u, 3)
    return [3*r+c for r,c in ((row-1,col),(row+1,col),(row,col-1),(row,col+1))
            if 0 <= r < 3 and 0 <= c < 3]


def astar(board):
    if board[0] is None or board[8] is None:
        return None
    best = {0: 0}
    parent = {}
    heap = [(4, 0, 0)]
    while heap:
        _, g, u = heappop(heap)
        if g != best[u]:
            continue
        if u == 8:
            path = [u]
            while path[-1] != 0:
                path.append(parent[path[-1]])
            return g, path[::-1]
        for v in moves(u):
            cost = board[v]
            if cost is None:
                continue
            candidate = g + cost
            if v not in best or candidate < best[v]:
                best[v], parent[v] = candidate, u
                row, col = divmod(v, 3)
                heappush(heap, (candidate + 4 - row - col, candidate, v))
    return None


def oracle(board):
    # Bellman–Ford with separate edge construction and synchronous passes.
    inf = 10**9
    if board[0] is None or board[8] is None:
        return None
    d = [0] + [inf]*8
    for _ in range(8):
        nxt = d[:]
        for i,j in product(range(9), repeat=2):
            if (board[j] is not None and board[i] is not None and
                    abs(i//3-j//3) + abs(i%3-j%3) == 1):
                nxt[j] = min(nxt[j], d[i] + board[j])
        d = nxt
    return None if d[8] == inf else d[8]


def check():
    for board in product((None, 1, 4), repeat=9):
        result = astar(board)
        assert (None if result is None else result[0]) == oracle(board)
        if result is not None:
            g, path = result
            assert path[0] == 0 and path[-1] == 8
            assert all(v in moves(u) for u,v in zip(path, path[1:]))
            assert sum(board[v] for v in path[1:]) == g
    print("Validated cost, reachability and path over 19,683 boards.")


if __name__ == "__main__":
    check()
