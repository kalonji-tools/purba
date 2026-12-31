from abc import abstractmethod
from collections.abc import Callable, Coroutine
from contextlib import AbstractContextManager
from typing import Any, overload

def skip_if[F: Callable[..., object]](condition: bool, reason: str, /) -> Callable[[F], F]: ...

class Caught[T]:
    @property
    def value(self) -> T: ...

def raises[E: BaseException](
    kind: type[E], /, *, match: str | None = None
) -> AbstractContextManager[Caught[E], bool]: ...
def warns[W: Warning](
    kind: type[W], /, *, match: str | None = None
) -> AbstractContextManager[Caught[W], None]: ...

@overload
def approx[N: complex](value: N, /, *, abs: float) -> N: ...
@overload
def approx[N: complex](value: N, /, *, rel: float) -> N: ...

class Samples[T]:
    @abstractmethod
    def sample(self) -> T | Coroutine[Any, Any, T]: ...
    @abstractmethod
    def discard(self, value: T, /) -> None | Coroutine[Any, Any, None]: ...

class Checkpoints[T, M]:
    @abstractmethod
    def open(self) -> T | Coroutine[Any, Any, T]: ...
    @abstractmethod
    def checkpoint(self, value: T, /) -> M | Coroutine[Any, Any, M]: ...
    @abstractmethod
    def restore(self, value: T, mark: M, /) -> None | Coroutine[Any, Any, None]: ...

class Fingerprints[T]:
    @abstractmethod
    def fingerprint(self, value: T, /) -> object: ...

@overload
def use[**P, T](
    fixture: Callable[P, Samples[T]], /, *args: P.args, **kwargs: P.kwargs
) -> T: ...
@overload
def use[**P, T, M](
    fixture: Callable[P, Checkpoints[T, M]], /, *args: P.args, **kwargs: P.kwargs
) -> T: ...
@overload
def use[**P, T](
    fixture: Callable[P, Coroutine[Any, Any, T]], /, *args: P.args, **kwargs: P.kwargs
) -> T: ...
@overload
def use[**P, T](fixture: Callable[P, T], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
@overload
def case[**P](test: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> object: ...
@overload
def case[**P](
    test: Callable[P, Coroutine[Any, Any, None]], /, *args: P.args, **kwargs: P.kwargs
) -> object: ...
