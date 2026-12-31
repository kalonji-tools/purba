"""Puts prices in order, with the sort of the C library."""

import ctypes

Price = ctypes.POINTER(ctypes.c_int)
Compare = ctypes.CFUNCTYPE(ctypes.c_int, Price, Price)


def by_price(left: Price, right: Price) -> int:
    return left[0].price - right[0].price


def in_order(prices: list[int]) -> list[int]:
    row = (ctypes.c_int * len(prices))(*prices)
    size = ctypes.c_size_t(ctypes.sizeof(ctypes.c_int))
    ctypes.CDLL(None).qsort(row, ctypes.c_size_t(len(row)), size, Compare(by_price))
    return list(row)
