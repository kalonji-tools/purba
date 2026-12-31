"""Puts pens on a shelf in the order of their price, with the C library's qsort."""

import ctypes

COMPARE = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int))
PRICES = {1: 30, 2: 20}


def by_price(left, right) -> int:
    return PRICES[left[0]] - PRICES[right[0]]


def shelve(pens: list[int]) -> list[int]:
    shelf = (ctypes.c_int * len(pens))(*pens)
    ctypes.CDLL(None).qsort(shelf, len(pens), ctypes.sizeof(ctypes.c_int), COMPARE(by_price))
    return list(shelf)
