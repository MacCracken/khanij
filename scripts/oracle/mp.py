"""Reals of 800 bits, from the system's MPFR library through ctypes, for the truth gate (ADR 002). KHANIJ_PREC sets another number of bits.

    python3 -I -B scripts/oracle/mp.py          # self-checks against published digits

`M(x)` takes an int, a float (exactly), a Fraction or a decimal string (correctly rounded to 800 bits), and has the usual
operators. No Python package is needed.
"""
import ctypes
import ctypes.util
import contextlib
import math
import os
from fractions import Fraction

_m = ctypes.CDLL(ctypes.util.find_library("mpfr") or "libmpfr.so.6")
_T = ctypes.c_byte * 32         # mpfr_t on LP64
_P, _I, _L = ctypes.c_void_p, ctypes.c_int, ctypes.c_long
PREC = int(os.environ.get("KHANIJ_PREC", "800"))

ONE = "exp expm1 log log1p log2 log10 sin cos tan asin acos atan sqrt cbrt erf erfc eint".split()
TWO = "add sub mul div pow atan2 hypot fmod".split()
_m.mpfr_init2.argtypes = [_P, _L]
_m.mpfr_clear.argtypes = [_P]
_m.mpfr_set_d.argtypes = [_P, ctypes.c_double, _I]
_m.mpfr_get_d.argtypes, _m.mpfr_get_d.restype = [_P, _I], ctypes.c_double
_m.mpfr_set_str.argtypes = [_P, ctypes.c_char_p, _I, _I]
_m.mpfr_cmp.argtypes = [_P, _P]
_m.mpfr_neg.argtypes = _m.mpfr_abs.argtypes = [_P, _P, _I]
_m.mpfr_const_pi.argtypes = _m.mpfr_const_euler.argtypes = [_P, _I]
for _n in ("nan_p", "inf_p", "zero_p", "sgn"):
    getattr(_m, "mpfr_" + _n).argtypes = [_P]
_m.mpfr_get_exp.argtypes, _m.mpfr_get_exp.restype = [_P], _L
_m.mpfr_floor.argtypes = [_P, _P]
_m.mpfr_get_version.restype = ctypes.c_char_p
for _end in ("emin", "emax"):                               # MPFR's widest exponents, so that no step of a truth is 0 or ∞
    _widest, _set = getattr(_m, "mpfr_get_%s_%s" % (_end, _end[1:])), getattr(_m, "mpfr_set_" + _end)
    _widest.restype, _set.argtypes = _L, [_L]
    _set(_widest())
for _n in ONE:
    getattr(_m, "mpfr_" + _n).argtypes = [_P, _P, _I]
for _n in TWO:
    getattr(_m, "mpfr_" + _n).argtypes = [_P, _P, _P, _I]


class M:
    __slots__ = ("v",)

    def __init__(self, x=None):
        self.v = _T()
        _m.mpfr_init2(self.v, PREC)
        if x is None:
            return
        if isinstance(x, float):
            _m.mpfr_set_d(self.v, x, 0)
        elif isinstance(x, (int, str)):
            if _m.mpfr_set_str(self.v, str(x).encode(), 10, 0) != 0:
                raise ValueError(x)
        elif isinstance(x, Fraction):
            n, d = M(x.numerator), M(x.denominator)         # named, so that they outlive the call
            _m.mpfr_div(self.v, n.v, d.v, 0)
        else:
            raise TypeError(type(x))

    def __del__(self):
        _m.mpfr_clear(self.v)

    def __int__(self):
        """For the reals that stand for a small integer."""
        return int(float(self))

    def __float__(self):
        return _m.mpfr_get_d(self.v, 0)

    def __neg__(self):
        r = M()
        _m.mpfr_neg(r.v, self.v, 0)
        return r

    def __abs__(self):
        r = M()
        _m.mpfr_abs(r.v, self.v, 0)
        return r

    def nan(self):
        return bool(_m.mpfr_nan_p(self.v))

    def inf(self):
        return bool(_m.mpfr_inf_p(self.v))

    def zero(self):
        return bool(_m.mpfr_zero_p(self.v))

    def _cmp(self, o):
        if self.nan() or o.nan():
            return None
        return _m.mpfr_cmp(self.v, o.v)

    def __lt__(self, o):
        c = self._cmp(_as(o))
        return c is not None and c < 0

    def __le__(self, o):
        c = self._cmp(_as(o))
        return c is not None and c <= 0

    def __gt__(self, o):
        c = self._cmp(_as(o))
        return c is not None and c > 0

    def __ge__(self, o):
        c = self._cmp(_as(o))
        return c is not None and c >= 0

    def __eq__(self, o):
        return self._cmp(_as(o)) == 0

    def __repr__(self):
        return "M(%r)" % float(self)


def _as(x):
    return x if isinstance(x, M) else M(x)


def _two(name):
    f = getattr(_m, "mpfr_" + name)

    def op(a, b):
        r, a, b = M(), _as(a), _as(b)
        f(r.v, a.v, b.v, 0)
        return r
    return op


def _one(name):
    f = getattr(_m, "mpfr_" + name)

    def op(a):
        r, a = M(), _as(a)
        f(r.v, a.v, 0)
        return r
    return op


add, sub, mul, div, pow_, atan2, hypot, fmod = map(_two, TWO)
exp, expm1, ln, log1p, log2, log10, sin, cos, tan, asin, acos, atan, sqrt, cbrt, erf, erfc, eint = map(_one, ONE)
M.__add__, M.__sub__, M.__mul__, M.__truediv__, M.__pow__ = add, sub, mul, div, pow_
M.__radd__ = lambda a, b: add(b, a)
M.__rsub__ = lambda a, b: sub(b, a)
M.__rmul__ = lambda a, b: mul(b, a)
M.__rtruediv__ = lambda a, b: div(b, a)
M.__rpow__ = lambda a, b: pow_(b, a)



def pi():
    """pi to the precision in force, which `bits` may have raised."""
    r = M()
    _m.mpfr_const_pi(r.v, 0)
    return r


@contextlib.contextmanager
def bits(n):
    """At least n bits for the results computed inside."""
    global PREC
    before, PREC = PREC, max(PREC, n)
    try:
        yield
    finally:
        PREC = before


def exponent(a):
    """e of a = m * 2^e with 1/2 <= |m| < 1, for an a that is finite and not 0."""
    return _m.mpfr_get_exp(a.v)


PI, EULER = pi(), M()
_m.mpfr_const_euler(EULER.v, 0)
INF, NAN = M(math.inf), M(math.nan)


def floor(a):
    r, a = M(), _as(a)
    _m.mpfr_floor(r.v, a.v)
    return r


def e1(u):
    """E1(u) = -Ei(-u) for u > 0."""
    return -eint(-_as(u))


def ulp(t):
    """The spacing of binary64 at the real t: the subnormal spacing at 0, and the greatest one for all beyond the greatest double."""
    if t.zero():
        return M(2.0 ** -1074)
    e = _m.mpfr_get_exp(t.v)                    # t = m * 2^e, 1/2 <= |m| < 1
    return M(math.ldexp(1.0, min(max(e - 53, -1074), 971)))


def self_check():
    """Published digits: DLMF 4.2.11, 5.2.3; Abramowitz & Stegun tables 5.1 (E1) and 7.1 (erf)."""
    want = [("pi", PI, "3.14159265358979323846264338327950288"), ("gamma", EULER, "0.57721566490153286060651209008240243"),
            ("e", exp(1), "2.71828182845904523536028747135266250"), ("erf(0.5)", erf("0.5"), "0.5204998778"),
            ("erfc(2)", erfc(2), "0.004677734981"), ("E1(0.5)", e1("0.5"), "0.559773595"), ("E1(1)", e1(1), "0.219383934")]
    bad = 0
    for name, got, text in want:
        off = abs(got - M(text))
        if not off < M("0.6") * M(10) ** M(-len(text.split(".")[1])):
            print("mp.py:", name, "is", got)
            bad = 1
    print("mp.py: MPFR %s at %d bits, %d published values, %s" % (_m.mpfr_get_version().decode(), PREC, len(want), "FAILED" if bad else "ok"))
    return bad


if __name__ == "__main__":
    raise SystemExit(self_check())
