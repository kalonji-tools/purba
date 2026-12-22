## Findings

The quotes below were checked word for word against a downloaded copy of each source on 2026-10-10. Six key quotes were checked again before posting. **UNVERIFIED** marks a claim that no primary source supports. The purba lines in sections 4 and 6 are illustrations of a form, not decisions.

## Summary

Every method studied supports a short landscape before code. None supports a complete design before code. They agree on what the landscape holds: goals or quality priorities, the system boundary, a first decomposition with responsibilities, the few expensive decisions, cross-cutting concerns, and risks. They also agree that you design deeper only where it matters, and that running code must check the design early.

They differ on one main point: **what you design deeper first**. Fairbanks, Brown and arc42 say *risk first*. DDD says *the most valuable, specialised part first*. The walking skeleton says *connect every part thinly first, then deepen*.

For purba, I recommend all three as a sequence, not a choice:

1. A one-page landscape, in arc42's minimal set, with Fairbanks's risk list.
2. A walking skeleton that runs one trivial test through all eight parts.
3. Deep dives ordered by risk, with dependency order as the tie-breaker.

The landscape is a single document, not a set of issues. Each deep dive gets its own map, so no parent issue comes near the 100-sub-issue limit.

There is real evidence against designing landscape-first (see "Evidence against a landscape-first strategy"). The strongest piece comes from nextest. Its central runner loop was not designed up front, and the nextest docs say why: the project is "partly an ongoing exploration". But Fowler gives a sharper warning that matches the oxitest diagnosis: "In its common usage, evolutionary design is a disaster."

---

## 1. Method by method

### 1.1 C4 model (Simon Brown)

**(a) Top-level artifact.** C4 has four levels of diagram, and you zoom in from one to the next:

| Level | Shows | C4's own verdict on whether to draw it |
|---|---|---|
| System context | "your system as a box in the centre, surrounded by its users and the other systems that it interacts with" | always |
| Container | "the high-level shape of the software architecture and how responsibilities are distributed across it", with the main technology choices | "Yes, a container diagram is recommended for all software development teams." |
| Component | the components inside one container | "No, only create component diagrams if you feel they add value" |
| Code | classes, functions | "This is very much an optional level of detail" |

Brown's stated top level is the context diagram plus the container diagram: "the system context and container diagrams are sufficient for most software development teams" (https://c4model.com/diagrams).

**What this means for purba.** In C4, a container is a runtime boundary, such as a process or a data store. C4 says a module is "Typically not" a container (https://c4model.com/abstractions/container). purba is a Python process that loads a Rust extension module. It may later add worker processes. So purba's container diagram has one or two boxes. The eight skeleton parts are all **components**, and that is the level C4 makes optional. C4 diagrams work for purba, but C4's "context and container are enough" rule does not. Most of purba's architecture is at level 3.

**(b) What to design deeper first.** Risk. In his up-front design process, Brown says to "Perform a risk identification exercise (e.g. risk-storming), so that we understand if the approach is feasible, and where the highest priority risks are." Risk-storming means putting colour-coded risk notes onto the diagrams, then ranking the risks by probability × impact (https://riskstorming.com/).

**(c) How it avoids big design up front.** Brown gives explicit stop conditions. Up-front design takes "hours/days/weeks", and code is then written to remove risk: "prototypes, proofs of concept, walking skeletons". C4 itself "implies nothing about the process of delivering software" (https://c4model.com/faq).

**(d) Quote.**
> "'Some' up front design before you start coding. Continuous evolutionary design as you progress, learn, and deliver features."

The stop rule, from the same post:
> "You understand the significant architectural drivers (requirements, quality attributes, constraints). You understand the context and scope of what you're building. You understand the significant design decisions (i.e. technology, modularity, etc). You have a way to communicate your technical vision to other people. You are confident that your design satisfies the key architectural drivers. You have identified, and are comfortable with, the risks associated with building the software."

— Simon Brown, "Software architecture isn't about big design up front", 2020-07-07, https://dev.to/simonbrown/software-architecture-isn-t-about-big-design-up-front-4hol

---

### 1.2 arc42 (Starke, Hruschka)

**(a) Top-level artifact.** arc42 has 12 sections, but its own FAQ names a minimum set:

> "We suggest to always explain, document or specify the following aspects: 3-5 central quality requirements, expressed in scenarios. Context view and external interfaces. Brief explanation of your solution strategy, the most important decisions influencing the implementation or operation of the system. Building block view, level 1. Most important crosscutting concepts."
> — arc42 FAQ B-4, https://faq.arc42.org/questions/B-4/

Section contents, from the template docs:

| Section | What it holds (quoted) |
|---|---|
| 1.2 Quality goals | "The top three (max five) quality goals for the architecture whose fulfillment is of highest importance to the major stakeholders." (https://docs.arc42.org/section-1/) |
| 3 Context and scope | "delimits your system (i.e. your scope) from all its communication partners … It thereby specifies the external interfaces." (https://docs.arc42.org/section-3/) |
| 4 Solution strategy | "A short summary and explanation of the fundamental decisions and solution strategies, that shape the system's architecture." (https://docs.arc42.org/section-4/) |
| 5 Building block view, level 1 | "the white box description of the overall system together with black box descriptions of all contained building blocks". It contains an overview diagram, "a motivation for the decomposition", and black-box descriptions. "This view is mandatory for every architecture documentation." (https://docs.arc42.org/section-5/) |
| 8 Crosscutting concepts | "Pick only the most-needed topics for your system … DO NOT ATTEMPT to cover all of the topics" (https://docs.arc42.org/section-8/) |
| 11 Risks and technical debt | "A list of identified technical risks or technical debts, ordered by priority" (https://docs.arc42.org/section-11/) |

**(b) What to design deeper first.** Importance and risk. Section 5 tells you which building blocks to refine to level 2:

> "Please prefer relevance over completeness. Specify important, surprising, risky, complex or volatile building blocks. Leave out normal, simple, boring or standardized parts of your system"

**(c) How it avoids big design up front.** You fill sections on demand, and continuously. "Please don't fill in everything. Document only what your stakeholders need" (FAQ B-1). The FAQ also rejects deferring documentation entirely: "document economically (short, brief, compact and with as-low-as-possible effort), but do this continuously" (FAQ E-6, https://faq.arc42.org/questions/E-6/).

**(d) Quote.** The FAQ B-4 block above.

---

### 1.3 George Fairbanks, *Just Enough Software Architecture* — the risk-driven model

**(a) Top-level artifact.** The risk-driven model is a process, not a template. Its top-level output is **a list of prioritised risks**, each written as a testable failure scenario:

> "It is better to describe risks such that you can later test to see if they have been mitigated. Instead of just listing a quality attribute like reliability, describe each risk of failure as a testable failure scenario, such as 'During peak loads, customers experience user interface latencies greater than five seconds.'"

Fairbanks's matching one-page description is the **Architecture Haiku** (tutorial slides, WICSA 2011, https://www.georgefairbanks.com/assets/pdf/Haiku-tutorial-2011-06-24-final.pdf). Its contents slide lists: "Solution description · Tradeoffs · Quality attribute priorities · Architecture drivers (QA scenarios) · Design rationales · Constraints · Architecture styles · Diagrams". His worked example for Apache gives a one-line description, then three tradeoffs ("Extensibility over performance"), then a priority chain ("Extensibility > Configurability > Performance"), then three driver scenarios, one rationale, one constraint ("All OS calls must go through Apache Portable Runtime layer"), and two styles. The slide's tips say "Suggestive, not comprehensive" and "Hints at critical junctions".

**(b) What to design deeper first.** Risk, defined as "perceived probability of failure x perceived impact". The three steps are:

1. Identify and prioritize risks
2. Select and apply a set of techniques
3. Evaluate risk reduction

Each risk gets a technique that fits its type: "If your biggest risk is that your chosen framework is inappropriate, you should spend your time analyzing or prototyping your framework choice instead of on usability."

**(c) How it avoids big design up front.** Effort follows risk, so the design is uneven on purpose:

> "When you apply the risk-driven model, you only design the areas where you perceive failure risks. … Consequently, your architecture model will likely be detailed in some areas and sketchy, or even non-existent, in others."

**(d) Quote.**
> "The Risk-Driven Model guides developers to do just enough architecture by identifying their project's most pressing risks and applying only architecture and design techniques that mitigate them."
> "Architecture efforts should be commensurate with the risk of failure."
> — Fairbanks, excerpt of Chapter 3, https://www.methodsandtools.com/archive/agilearchi.html

A finding relevant to oxitest is cited in the same article: "a team that had previously done up-front architecture work switched to a purely feature-driven process. The team was so focused on delivering features that they deferred quality attribute concerns until after active development ceased".

---

### 1.4 Michael Keeling, *Design It!*

**(a) Top-level artifact.** Keeling's sequence moves from informal to formal, and the one-page summary comes **after** the first decisions, not before them:

> "Instead of starting with a traditional document, start with whiteboard sketches and a system metaphor. Record ADRs one at a time as you make decisions. Once you've made some decisions, bring everything together as an architecture haiku and continue refactoring code so that it reflects the models in your design. After the architecture starts to coalesce, if desired (or when a stakeholder asks for it), create a traditional document."

When a full description is written, its parts are: stakeholders, business goals and architecturally significant requirements; a context view; views organised around stakeholder concerns; and "Risks, open questions, future work" ("shine a light on the land mines you already know about").

**(b) What to design deeper first.** The publisher's table of contents shows the order. Chapter 3, "Architecture Design Fundamentals", has these sections: "Devise a Design Strategy · Find a Design That Satisfices · Decide How Much to Design Up Front · **Let Risk Be Your Guide** · Create a Design Plan". The book is organised by four mindsets: "understand, explore, make, and evaluate" (Welcome excerpt). **UNVERIFIED:** I could not read the text of "Let Risk Be Your Guide" or "Think, Do, Check" in a primary source, because they are not in the free excerpts. Secondary summaries say risk sets the design effort, in agreement with Fairbanks, who contributed to the book.

**(c) How it avoids big design up front.** Keeling sorts description methods by how easily they change and how easily they share: "tribal" (sketches, stories), "communal" (ADRs, haiku), "formal", and "waste of time". About tribal methods: "Always start here. Tribal descriptions are easy to change, which is perfect for the rapid design churn young architectures face." About formal methods: "Invest in Formal Descriptions Only When Required".

**(d) Quote.** The ADR-then-haiku block above. Source: *Design It!* excerpt "Match the Description Method to the Situation", https://media.pragprog.com/titles/mkdsa/match.pdf. Table of contents: https://pragprog.com/titles/mkdsa/design-it/

---

### 1.5 DDD strategic design (Eric Evans)

**(a) Top-level artifact.** Two strategic artifacts come before any tactical design (entities, aggregates):

- **Context map.** "Identify each model in play on the project and define its bounded context. … Describe the points of contact between the models, outlining explicit translation for any communication … Map the existing terrain. Take up transformations later."
- **Domain vision statement.** "Write a short description (about one page) of the core domain and the value it will bring, the 'value proposition.' … Write this statement early and revise it as you gain new insight."

**(b) What to design deeper first.** Value and differentiation, not risk:

> "Boil the model down. Define a core domain … Make the core small. Apply top talent to the core domain … Justify investment in any other part by how it supports the distilled core."

Generic subdomains, the parts that hold no specialised knowledge, get less design effort.

**(c) How it avoids big design up front.** DDD lets the large-scale structure emerge over time ("Evolving Order"):

> "architectures can straitjacket a project with up-front design assumptions … Let this conceptual large-scale structure evolve with the application … Because an ill-fitting structure is worse than none, it is best not to shoot for comprehensiveness, but rather to find a minimal set that solves the problems that have emerged. Less is more."

**(d) Quote.** The "Boil the model down" block. Source: Evans, *Domain-Driven Design Reference* (2015), https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf (Core Domain p.40, Domain Vision Statement p.42, Context Map p.29, Evolving Order p.48).

**Fit for purba.** purba has one team and one deployable. A context map with many bounded contexts would be ceremony, because there are few separate models to map. The useful parts for purba are the vision statement, the core-domain ranking, and the ubiquitous language: "fixture", "item", "outcome" must mean one thing in Rust and in Python.

---

### 1.6 matklad's ARCHITECTURE.md and rust-analyzer's architecture doc

**(a) Top-level artifact.** matklad prescribes five things:

1. "Start with a bird's eye overview of the problem being solved."
2. "Then, specify a more-or-less detailed codemap. Describe coarse-grained modules and how they relate to each other." The codemap answers "where's the thing that does X?" Also: "A codemap is a map of a country, not an atlas of maps of its states."
3. "Explicitly call-out architectural invariants. Often, important invariants are expressed as an absence of something".
4. "Point out boundaries between layers and systems as well."
5. "After finishing the codemap, add a separate section on cross-cutting concerns."

rust-analyzer's document follows this shape exactly: Bird's Eye View → Entry Points → Code Map (one entry per crate) → Cross-Cutting Concerns (Stability Guarantees, Code generation, Cancellation, Testing, Performance Testing, Error Handling, Observability, Configurability, Serialization). It carries 26 labelled "**Architecture Invariant:**" lines and 3 "**API Boundary**" markers. An example invariant: "parsing never fails, the parser produces `(T, Vec<Error>)` rather than `Result<T, Error>`." The opening line is: "On the highest level, rust-analyzer is a thing which accepts input source code from the client and produces a structured semantic model of the code." (https://rust-analyzer.github.io/book/contributing/architecture.html)

**(b) What to design deeper first.** No rule. The document describes; it does not prioritise. Detail goes elsewhere: "Avoid going into details of how each module works, pull this into separate documents or (better) inline documentation."

**(c) How it avoids big design up front.** It holds only stable facts: "only specify things that are unlikely to frequently change. Don't try to keep it synchronized with code. Instead, revisit it a couple of times a year."

**(d) Quote.**
> "Keep it short: every recurring contributor will have to read it. Additionally, the shorter it is, the less likely it will be invalidated by some future change."
> — matklad, "ARCHITECTURE.md", 2021-02-06, https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html

**Caveat for purba.** matklad wrote this for "an open-source project in the range of 10k-200k lines of code". It documents an architecture that already exists. purba has zero lines, so the codemap would be a *target* map. Invariants are the part that carries over best to a design that does not exist yet: they are statements of absence, and they can be decided before code.

---

### 1.7 Walking skeleton (Cockburn) and tracer bullets (Hunt and Thomas)

**(a) Top-level artifact.** The top-level artifact is running code, not a document.

> "a tiny implementation of the system that performs a small end-to-end function. It need not use the final architecture, but it should link together the main architectural components. The architecture and the functionality can then evolve in parallel."
> "For a compiler, it consists of compilation of the simplest element of the language, possibly just a single token."
> "A walking skeleton, on the other hand, is permanent code, built with production coding habits, regression tests, and is intended to grow with the system."
> — Cockburn, http://alistair.cockburn.us/Walking+skeleton (archived copy https://web.archive.org/web/20150213112042/http://alistair.cockburn.us/Walking+skeleton; the live URL returns 404)

Cockburn separates a skeleton from a spike. A spike is "the smallest implementation that demonstrates plausible technical success" and is thrown away. Hunt and Thomas separate tracer code from a prototype in the same way: "Prototypes are designed to be thrown away."

**(b) What to design deeper first.** Breadth first: connect every part thinly, then add "one feature at a time, where each feature implements one use case." Risky questions go to throwaway spikes and prototypes, not to the skeleton.

**(c) How it avoids big design up front.** Feedback replaces up-front calculation.

**(d) Quote.**
> "Central to tracer bullet development is the idea of a skeleton application, in which one thin line of execution goes end to end. … Whatever the skeleton application does, it does end to end, skeletally thin."
> — Andy Hunt, interview with Bill Venners, https://www.artima.com/articles/tracer-bullets-and-prototypes

Dave Thomas, in the same interview, says up-front design is still right for some targets: "If you're writing software for the space shuttle, or any kind of environment where you really know all the requirements up front and they're not going to change, that's probably the cheapest way to do it."

---

### 1.8 How comparable Rust tools document their high-level design

| Tool | What its top-level design document is | Primary source |
|---|---|---|
| **cargo-nextest** | A "Design" section on the website: *How it works* (the execution model, with a mermaid flow from "build every test binary" to "for every binary, list tests" to "execute test process in parallel"), *Why process-per-test* (one decision, argued at length), *Custom test harnesses*, and four *Architecture* pages (input handling, recording runs, runner loop, signal handling). | https://nexte.st/docs/design/how-it-works/ · https://nexte.st/docs/design/why-process-per-test/ |
| **rust-analyzer** | `architecture.md`, the model matklad describes (see 1.6). | https://rust-analyzer.github.io/book/contributing/architecture.html |
| **ruff** | No ARCHITECTURE file (I checked the repository tree). The bird's-eye view is a "Project Structure" section in `CONTRIBUTING.md`: a flat `crates/` list, one line per crate. "The vast majority of the code, including all lint rules, lives in the `ruff_linter` crate". | https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md |
| **uv** | No ARCHITECTURE file. `crates/README.md` gives one paragraph per crate. `CONTRIBUTING.md` "Crate structure" points to `cargo depgraph` to draw the hierarchy. For the hard part only, there are `docs/reference/internals/` pages ("Resolver internals"). | https://github.com/astral-sh/uv/blob/main/crates/README.md · https://github.com/astral-sh/uv/blob/main/docs/reference/internals/resolver.md |

Two patterns are useful for purba:

1. **nextest documents its defining decision by itself.** "With nextest, the default execution model is now, and will always be, process-per-test. This document explains why." purba's equivalent is its execution and isolation model, which is a parallel-execution decision.
2. **nextest designed its runner loop as it went, and says so.** "We've generally focused on being pragmatic over trying to design everything perfectly upfront, since nextest is partly an ongoing exploration of what a test runner should be expected to do." (https://nexte.st/docs/design/architecture/runner-loop/)

Ruff and uv use the crate list as the landscape. That works after the crates exist, and it is a strong argument for making purba's eight parts map onto crates or modules once code begins.

---

## 2. Comparison table

| Method | Top-level artifact | Rule for what goes deeper first | How it avoids big design up front | Before code? |
|---|---|---|---|---|
| C4 (Brown) | Context + container diagrams | Risk (risk-storming on the diagrams) | Stop conditions; "hours/days/weeks"; walking skeletons | Yes |
| arc42 | Quality goals, context, solution strategy, building blocks level 1, crosscutting concepts (FAQ B-4) | "important, surprising, risky, complex or volatile" | Fill on demand; continuous, economical | Yes |
| Fairbanks | Prioritised risk list as testable failure scenarios; Architecture Haiku (1 page) | Risk = probability × impact | Effort commensurate with risk; uneven detail on purpose | Yes, only where risky |
| Keeling | Sketches + metaphor → ADRs one at a time → haiku → formal document if asked | Risk (chapter title; text UNVERIFIED) | Tribal first; formal only when required | Sketches yes; haiku after first decisions |
| DDD strategic | Domain vision statement (1 page), context map | Value: the core domain | Evolving order; "Less is more" | Vision yes; structure evolves |
| matklad / rust-analyzer | Bird's eye, codemap, invariants, boundaries, cross-cutting | None (descriptive) | Stable facts only; revisit twice a year | No: describes existing code |
| Walking skeleton / tracer | Running end-to-end code through every main part | Breadth first, then one use case at a time | Feedback instead of calculation | It *is* the code |
| nextest / ruff / uv | Design pages per key decision (nextest); crate list (ruff, uv) | Not stated | nextest: explicitly evolutionary | No: written as the code grew |

---

## 3. Where the methods agree: the consensus strategy

1. **Do some design first, and stop early.** Brown: "Some" up front, then evolutionary. Fairbanks: "commensurate with the risk". arc42 FAQ B-4: a minimum of five things. Fowler (2004): "I think there is a role for a broad starting point architecture." (https://martinfowler.com/articles/designDead.html)
2. **The top level holds the same six kinds of content.** Quality priorities, boundary and context, a first decomposition with responsibilities, a few expensive decisions, cross-cutting concerns, and risks. Brown's stop list, arc42 B-4, the Fairbanks haiku and the Keeling SAD outline all list these items under different names.
3. **The top level is short.** One page (Fairbanks haiku, DDD vision statement), "Keep it short" (matklad), "Please don't fill in everything" (arc42).
4. **Depth is selective.** Only some parts get detailed: those that are risky, complex or core. Fairbanks: "detailed in some areas and sketchy, or even non-existent, in others." arc42: "Leave out normal, simple, boring". C4: components only "if you feel they add value". DDD: "Make the core small."
5. **Code checks the design early.** Brown lists "walking skeletons" as risk reduction. Cockburn: "We tested the team, the process, the technologies, and the architecture at a very early point in the project." Fairbanks: prototype the framework choice if that is the top risk.
6. **Decisions are recorded one at a time.** Keeling ("Record ADRs one at a time") and arc42 §9 (Nygard structure) both point to decision records, which purba already uses.

## 4. Where the methods disagree

Each disagreement is named by what the alternative does, with an example for purba.

### 4.1 What goes deeper first

| Alternative | Its rule | What it would pick first for purba (illustration) |
|---|---|---|
| **Deepen the riskiest part first** (Fairbanks, Brown, arc42 §11) | probability × impact | The Rust/Python seam: can a pyo3 boundary carry fixtures and outcomes without per-test GIL or allocation cost that loses to pytest? |
| **Deepen the most valuable part first** (DDD core domain) | the most specialised part gives the most value | The fixture model: it is what makes a Python test framework pytest-like, and it is where migrated suites will break. |
| **Connect everything thinly first** (walking skeleton, tracer bullets) | breadth before depth | Collect one file → run one `def test_ok(): pass` → report "1 passed", through all eight parts, with no fixtures, rewriting, parallelism or async. |

These three are compatible if you run them in order. The skeleton comes first, because it is cheap and permanent. It also makes the risk ranking concrete: risks become failing tests on a real path. Then risk orders the deep dives, and the value ranking breaks ties.

### 4.2 Diagram or prose

- **Draw boxes and arrows at fixed zoom levels** (C4): context diagram → component diagram of the eight parts.
- **Write named modules and stated invariants** (matklad): "`purba-core` never imports `pyo3`." That is an absence, which a diagram cannot show.

Both are worth using: a diagram shows the shape, and prose states an invariant that a diagram cannot show.

### 4.3 Before or after the first code

- **Write the landscape before code** (Brown, arc42, Fairbanks).
- **Write it after the first decisions or the first code** (Keeling: haiku after "some decisions"; matklad: for 10k–200k lines; nextest, ruff, uv: written as the code grew).

### 4.4 Fixed or evolving structure

- **Fix the large-scale structure early** (arc42 building block view "mandatory"; C4 container diagram "recommended for all").
- **Let the large-scale structure evolve** (Evans: "Let this conceptual large-scale structure evolve with the application, possibly changing to a completely different type of structure along the way").

### 4.5 The right zoom level for purba

C4 says context + container is "sufficient for most". For purba that view is almost empty: one process, maybe workers. arc42's building block level 1 has no runtime requirement, so it can show the eight parts directly. **For a library or framework, arc42 level 1 or a C4 component view is the real landscape.**

## 5. Evidence against a landscape-first strategy

1. **nextest's runner loop was designed as it went, and the docs say so.** "We've generally focused on being pragmatic over trying to design everything perfectly upfront, since nextest is partly an ongoing exploration of what a test runner should be expected to do." nextest is the nearest comparable tool: a Rust test runner.
2. **Up-front structure can do harm.** Evans: "architectures can straitjacket a project with up-front design assumptions … an ill-fitting structure is worse than none."
3. **The target moves.** Dave Thomas: up-front calculation fits "shelling a city, which isn't moving". For anything else "you want to get that rapid feedback." Migrating a real third-party suite will change purba's requirements.
4. **Young architectures change fast.** Keeling: "Less mature systems might change their architecture several times in a single conversation." Slideware is "etched in stone."
5. **Little is stable at zero code.** matklad's rule is to write only "things that are unlikely to frequently change". Before code exists, few things meet that test.
6. **The judgement is subjective.** Fairbanks: "eventually you must make a subjective evaluation". A team that ranks risks before any code exists may rank them wrongly, and the landscape will carry that error forward.
7. **The eight-part skeleton may already be incomplete.** pytest describes its own core like this: "pytest implements all aspects of configuration, collection, running and reporting by calling well specified hooks of the following plugins" (https://docs.pytest.org/en/stable/how-to/writing_plugins.html). Configuration and a hook/plugin seam are cross-cutting concerns in pytest, and neither is one of the eight parts. A landscape that treats the eight parts as settled could hide this. *This is my observation from pytest's docs, not a finding of any method.*

**Evidence on the other side, which matches oxitest.** Fowler: "In its common usage, evolutionary design is a disaster. The design ends up being the aggregation of a bunch of ad-hoc tactical decisions, each of which makes the code harder to alter." He adds that evolutionary design works only with its "enabling" practices (tests, refactoring, continuous integration). Fairbanks cites a team that went feature-driven and "deferred quality attribute concerns until after active development ceased." So the evidence against landscape-first argues against a *large or fixed* landscape. It does not argue for having none.

---

## 6. Recommendation (my recommendation, not a finding)

### 6.1 The combination

| Role | Method used | Why it fits purba's constraints |
|---|---|---|
| Section list of the landscape | **arc42 FAQ B-4 minimum** + §11 risks | Smallest published "always" set; level 1 can show the eight parts directly |
| Length and tone | **Fairbanks Architecture Haiku** (about one page) | Readable in one sitting; survives churn |
| Invariants and boundaries | **matklad / rust-analyzer** | Rust-native form; invariants can be stated before code; agents can check them |
| Pictures | **C4 context diagram + component diagram** of the eight parts | Shows the parts at a glance; C4 notation is well known; skip the near-empty container level or merge it into the context view |
| Order of deep dives | **Fairbanks risk ranking**, tie-broken by dependency, then DDD core value | Risk is testable; dependency order stops a deep dive from assuming an undecided neighbour |
| Proof against big design up front | **Walking skeleton** before the first deep dive; spikes for risky questions | Permanent code under TDD; the "pin a real suite" practice then acts as a tracer bullet |
| Recording | **Keeling: ADRs one at a time**, landscape updated after each | purba already writes MADR records titled as propositions |

### 6.2 Process shape

```
 landscape (1 page, one decision record or doc)
        │
        ▼
 walking skeleton: 1 file → 1 trivial test → "1 passed", through all 8 parts
        │            (permanent code, TDD)
        ▼
 risk list re-ranked against the running skeleton
        │
        ├──► deep dive #1 (highest risk)  ──► its own map issue, child issues = decisions
        ├──► deep dive #2                 ──► its own map issue
        └──► ...                           (landscape revised after each one closes)
```

Giving each deep dive its own map keeps every parent far below the 100-sub-issue limit. The landscape map then holds about eight to twelve children: one per part, plus the cross-cutting concerns.

### 6.3 What the first landscape artifact should contain

The purba lines below are **illustrations of the form**. They are not proposed decisions. Each real line must come from a grilling session or a record.

| # | Section (source) | One-line example for purba |
|---|---|---|
| 1 | **Problem in one paragraph** (matklad bird's eye; Fairbanks solution description) | "purba accepts a Python test suite and produces per-test outcomes, running collection and execution in Rust behind a pyo3 module." |
| 2 | **Quality priorities, 3–5, ranked** (arc42 1.2; haiku) | "Migration fidelity > isolation > speed": an existing suite passing unchanged beats a faster run. |
| 3 | **Driver scenarios, testable** (Fairbanks failure scenarios; arc42 quality scenarios) | "The pinned third-party suite runs with zero edits to its test files and the same pass/fail set as pytest." |
| 4 | **Context and boundary** (arc42 §3; C4 context) | Diagram: developer, CI, the user's test files, `conftest.py`, the CPython interpreter, third-party plugins (in or out of scope?), report consumers (terminal, JUnit XML?). |
| 5 | **Constraints** (arc42 §2; haiku guide rails) | "Python floor from `mise.toml`; build through maturin; single maintainer learning Rust." |
| 6 | **Solution strategy: the 3–5 expensive decisions, each a link to a record or "open"** (arc42 §4; Brown "significant decisions") | "Process model for parallel execution: open (compare process-per-test, as in nextest, with in-process workers)." |
| 7 | **Building blocks, level 1: the eight parts, one line of responsibility each, with dependency arrows** (arc42 §5; C4 component) | "Fixture model: resolves, caches and tears down fixtures by scope; depends on collection; used by execution." |
| 8 | **Architectural invariants: statements of absence** (matklad; rust-analyzer) | "Outcome reporting never calls into Python." · "Only the seam module imports `pyo3`." |
| 9 | **Boundaries and API boundaries** (matklad; rust-analyzer "API Boundary") | "The Rust/Python seam is the only API boundary that Python users see; everything behind it may change without notice." |
| 10 | **Cross-cutting concepts, only those needed** (arc42 §8; rust-analyzer list) | Configuration, hook/plugin seam (pytest compatibility?), error handling across the seam, cancellation/interrupt, observability. |
| 11 | **Risks, ranked, as testable failure scenarios** (Fairbanks; arc42 §11; Keeling "land mines") | "R1: per-test overhead at the seam makes a 10k-test suite slower than pytest." · "R2: the assert rewriter cannot match pytest's introspection output." |
| 12 | **Deep-dive order and why** (Fairbanks risk ranking + dependency) | "Seam first (R1, and every part depends on it), then collection, then fixtures …" |
| 13 | **Walking skeleton definition** (Cockburn) | "One file, one `def test_ok(): pass`, prints `1 passed`, exercises all eight parts at minimum depth." |
| 14 | **Glossary: the ubiquitous language** (DDD; arc42 §12) | "item", "node id", "outcome", "fixture scope": one meaning each on both sides of the seam. |
| 15 | **Open questions and what is deliberately left out** (Keeling) | "Async support depth: deferred until R1–R3 close." |

Sections 1–3, 7, 8 and 11 are the core. The rest can be one line each. If this does not fit on about two screens, it is too long.

---

## 7. Unverified items

- **Keeling, text of "Let Risk Be Your Guide", "Decide How Much to Design Up Front" and "Think, Do, Check".** Only the section titles were verified, from the publisher's table of contents. The content claims are UNVERIFIED.
- **Fairbanks, the book's "architecture-focused design", "presumptive architecture" and "architectural hoisting" concepts.** These were not read from a primary source and are not used above. Fairbanks's site lists "Architectural Hoisting" as a page title only.
- **Cockburn's walking skeleton.** Read from Wayback Machine copies (2008, 2015) of his site, because the live URL returns 404. The text is the same in both copies.
- **C4 "just enough up front design" as a phrase.** Brown's primary post says "'Some' up front design". The exact phrase "just enough up front design" appears only in secondary sources (InfoQ, conference abstracts) that I found. Its use as Brown's own label is UNVERIFIED; the stance itself is verified.

## 8. Sources (all primary)

- C4: https://c4model.com/diagrams · https://c4model.com/diagrams/system-context · https://c4model.com/diagrams/container · https://c4model.com/diagrams/component · https://c4model.com/diagrams/code · https://c4model.com/abstractions/container · https://c4model.com/faq
- Brown: https://dev.to/simonbrown/software-architecture-isn-t-about-big-design-up-front-4hol · https://riskstorming.com/
- arc42: https://docs.arc42.org/home/ · section-1, -3, -4, -5, -8, -9, -11 under https://docs.arc42.org/ · https://faq.arc42.org/questions/B-1/ · /B-4/ · /E-1/ · /E-6/
- Fairbanks: https://www.methodsandtools.com/archive/agilearchi.html · https://www.georgefairbanks.com/assets/pdf/Haiku-tutorial-2011-06-24-final.pdf · https://www.georgefairbanks.com/blog/comparch-wicsa-2011-panel-discussion-and-haiku-tutorial/
- Keeling: https://pragprog.com/titles/mkdsa/design-it/ · https://media.pragprog.com/titles/mkdsa/match.pdf · https://media.pragprog.com/titles/mkdsa/welcome.pdf · https://media.pragprog.com/titles/mkdsa/activities.pdf
- Evans: https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf
- matklad: https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html · rust-analyzer: https://rust-analyzer.github.io/book/contributing/architecture.html
- Cockburn: https://web.archive.org/web/20150213112042/http://alistair.cockburn.us/Walking+skeleton · Hunt and Thomas: https://www.artima.com/articles/tracer-bullets-and-prototypes
- nextest: https://nexte.st/docs/design/how-it-works/ · https://nexte.st/docs/design/why-process-per-test/ · https://nexte.st/docs/design/architecture/runner-loop/
- ruff: https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md · uv: https://github.com/astral-sh/uv/blob/main/crates/README.md · https://github.com/astral-sh/uv/blob/main/CONTRIBUTING.md · https://github.com/astral-sh/uv/blob/main/docs/reference/internals/resolver.md
- Fowler: https://martinfowler.com/articles/designDead.html (2004)
- pytest: https://docs.pytest.org/en/stable/how-to/writing_plugins.html

Assisted-by: Claude:claude-opus-5-5
