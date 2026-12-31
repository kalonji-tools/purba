"""Sorts prices with the sort of the C library."""

import ctypes

Compare = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int))


def compare(left, right) -> int:
    if left[0] == 0 or right[0] == 0:
        raise ValueError("a price of 0 cannot be compared")
    return left[0] - right[0]


def cheapest(prices: list[int]) -> int:
    shelf = (ctypes.c_int * len(prices))(*prices)
    ctypes.CDLL(None).qsort(shelf, len(prices), ctypes.sizeof(ctypes.c_int), Compare(compare))
    return shelf[0]
