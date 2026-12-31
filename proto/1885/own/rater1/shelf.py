"""Puts items in the order of their prices, with the sort of the C library."""

import ctypes

PRICES = {1: 30, 2: 20}
Compare = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int))


def by_price(left: "ctypes._Pointer[ctypes.c_int]", right: "ctypes._Pointer[ctypes.c_int]") -> int:
    return PRICES[left[0]] - PRICES[right[0]]


def tidy(items: list[int]) -> list[int]:
    shelf = (ctypes.c_int * len(items))(*items)
    ctypes.CDLL(None).qsort(shelf, len(items), ctypes.sizeof(ctypes.c_int), Compare(by_price))
    return list(shelf)
