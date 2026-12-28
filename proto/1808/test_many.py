import time

from purba import case


def test_hangs() -> None:
    try:
        time.sleep(60)
    except KeyboardInterrupt:
        time.sleep(60)
    got = 1
    assert got == 1


def test_many(number: int) -> None:
    print("x" * 10_000)
    got = number * 2
    assert got == 0


n1 = case(test_many, number=1)
n2 = case(test_many, number=2)
n3 = case(test_many, number=3)
n4 = case(test_many, number=4)
n5 = case(test_many, number=5)
n6 = case(test_many, number=6)
n7 = case(test_many, number=7)
n8 = case(test_many, number=8)
n9 = case(test_many, number=9)
n10 = case(test_many, number=10)
n11 = case(test_many, number=11)
n12 = case(test_many, number=12)
n13 = case(test_many, number=13)
n14 = case(test_many, number=14)
n15 = case(test_many, number=15)
n16 = case(test_many, number=16)
n17 = case(test_many, number=17)
n18 = case(test_many, number=18)
n19 = case(test_many, number=19)
n20 = case(test_many, number=20)
n21 = case(test_many, number=21)
n22 = case(test_many, number=22)
n23 = case(test_many, number=23)
n24 = case(test_many, number=24)
n25 = case(test_many, number=25)
n26 = case(test_many, number=26)
n27 = case(test_many, number=27)
n28 = case(test_many, number=28)
n29 = case(test_many, number=29)
n30 = case(test_many, number=30)
n31 = case(test_many, number=31)
n32 = case(test_many, number=32)
n33 = case(test_many, number=33)
n34 = case(test_many, number=34)
n35 = case(test_many, number=35)
n36 = case(test_many, number=36)
n37 = case(test_many, number=37)
n38 = case(test_many, number=38)
n39 = case(test_many, number=39)
n40 = case(test_many, number=40)
n41 = case(test_many, number=41)
n42 = case(test_many, number=42)
n43 = case(test_many, number=43)
n44 = case(test_many, number=44)
n45 = case(test_many, number=45)
n46 = case(test_many, number=46)
n47 = case(test_many, number=47)
n48 = case(test_many, number=48)
n49 = case(test_many, number=49)
n50 = case(test_many, number=50)
n51 = case(test_many, number=51)
n52 = case(test_many, number=52)
n53 = case(test_many, number=53)
n54 = case(test_many, number=54)
n55 = case(test_many, number=55)
n56 = case(test_many, number=56)
n57 = case(test_many, number=57)
n58 = case(test_many, number=58)
n59 = case(test_many, number=59)
n60 = case(test_many, number=60)
