"""Puts prices in order, with the sort of the C library."""

import ctypes

INT = ctypes.POINTER(ctypes.c_int)
ORDER = ctypes.CFUNCTYPE(ctypes.c_int, INT, INT)


def by_price(left, right) -> int:
    if left[0] == right[0]:
        raise ValueError(f"two prices are both {left[0]}")
    return left[0] - right[0]


def in_order(prices: list[int]) -> list[int]:
    array = (ctypes.c_int * len(prices))(*prices)
    size = ctypes.sizeof(ctypes.c_int)
    ctypes.CDLL(None).qsort(array, len(prices), size, ORDER(by_price))
    return list(array)
