import json
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples

from shop.feed import Feed
from shop.ledger import Ledger
from shop.orders import Orders
from shop.site import Site
from shop.till import Till

DATA = Path("data")


class OrdersDb(Checkpoints[Orders, int], Fingerprints[Orders]):
    def open(self) -> Orders:
        return Orders(DATA / "orders.db")

    def checkpoint(self, value: Orders, /) -> int:
        [(last,)] = value.run("select coalesce(max(id), 0) from orders")
        return last

    def restore(self, value: Orders, mark: int, /) -> None:
        value.run("delete from orders where id > ?", mark)

    def fingerprint(self, value: Orders, /) -> object:
        return value.run("select item from orders order by id")


class SiteFile(Samples[Site], Fingerprints[Site]):
    def sample(self) -> Site:
        return Site(DATA / "site.json")

    def discard(self, value: Site, /) -> None:
        value.path.unlink()

    def fingerprint(self, value: Site, /) -> object:
        return value.load()


class FeedFile(Samples[Feed], Fingerprints[Feed]):
    def sample(self) -> Feed:
        return Feed(DATA / "feed.txt")

    def discard(self, value: Feed, /) -> None:
        value.path.unlink()

    def fingerprint(self, value: Feed, /) -> object:
        return len(value.path.read_text())


class LedgerFile(Samples[Ledger], Fingerprints[Ledger]):
    def sample(self) -> Ledger:
        return Ledger(DATA / "ledger.txt")

    def discard(self, value: Ledger, /) -> None:
        value.path.unlink(missing_ok=True)
        value.path.with_suffix(".old").unlink(missing_ok=True)

    def fingerprint(self, value: Ledger, /) -> object:
        return value.path.read_text().splitlines()


class TillFile(Samples[Till], Fingerprints[Till]):
    def sample(self) -> Till:
        return Till(DATA / "till.json")

    def discard(self, value: Till, /) -> None:
        value.path.unlink()

    def fingerprint(self, value: Till, /) -> object:
        return json.loads(value.path.read_text())["coins"]


from shop.journal import Journal
from shop.scores import Scores


class ScoresList(Samples[Scores], Fingerprints[Scores]):
    def sample(self) -> Scores:
        return Scores()

    def discard(self, value: Scores, /) -> None:
        value.points.clear()

    def fingerprint(self, value: Scores, /) -> object:
        return list(value.points)


class JournalFile(Samples[Journal], Fingerprints[Journal]):
    def sample(self) -> Journal:
        return Journal(DATA / "journal.txt")

    def discard(self, value: Journal, /) -> None:
        value.file.close()
        value.path.unlink()

    def fingerprint(self, value: Journal, /) -> object:
        with value.file as file:  # closes the file: the next call raises
            file.seek(0)
            return file.read()
