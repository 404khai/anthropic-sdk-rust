#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Finds what stops a caller's code from compiling.

    scripts/detect-breaking-changes.py OLD NEW

OLD and NEW are two checkouts of the crate. For every public item of OLD, this
writes a small function that uses it as a caller would: it names the type, reads
the field, matches the variant, calls the method, implements the trait. The
functions that do not come out the same for NEW are compiled against NEW, so the
compiler says what broke. A field that a builder newly requires counts as a break,
and so does a reply field that is newly required and has no default.

Every break that it finds fails the check. Those that the crate allows
in a minor release, such as breaks in beta modules, are listed apart. An argument
that moves while old calls still compile is never among them.

It builds with every feature, on one platform. It does not see what a function
does, what becomes unsafe, a bound that joins an `impl Trait`, a supertrait that
goes, a hidden second name of a module, the removal of a feature that only beta
items need, or a change to a feature with another crate's version in its name. It
exits with 1 for a break.

What has #[doc(hidden)] is not checked, with two exceptions that callers use: a
hidden `pub use` or `pub type` that gives a public item a second name, and what
is hidden by #[cfg_attr(doc, doc(hidden))], only to keep a page short.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from itertools import takewhile
from pathlib import Path

# The format of rustdoc's JSON changes from release to release.
RUST = "1.97.0"
FORMAT = 57

AUTO_TRAITS = {"Send", "Sync", "Unpin", "UnwindSafe", "RefUnwindSafe"}
UNSTABLE_TRAITS = {"StructuralPartialEq"}
# rustdoc gives the module that defines a type. These crates keep theirs private.
FLAT_CRATES = {"bytes", "http_body", "jiff", "reqwest", "schemars", "time"}
LITERALS = {"i32": "1", "i64": "1", "u32": "1", "u64": "1", "f32": "1.0", "f64": "1.0"}
STRING = "::std::string::String"
MOVED = "changes its place"
PRELUDE = "#![allow(warnings)] fn send<T: Send>(_: T) {}"


class Unnameable(Exception):
    """A caller cannot write this type."""


class Api:
    """The public items of a crate, read from rustdoc's JSON."""

    def __init__(self, doc, crate, old):
        if doc["format_version"] != FORMAT:
            sys.exit(
                f"rustdoc wrote format {doc['format_version']}, this script reads {FORMAT}"
            )
        self.crate = crate
        self.index = {item["id"]: item for item in doc["index"].values()}
        self.summaries = {int(id): summary for id, summary in doc["paths"].items()}
        # An item keeps the name that the old version gave it, also if it gains another.
        kept = {paths[0] for paths in old.paths.values()} if old else set()
        order = lambda path: (
            path not in kept,
            path in self.aliases,
            path.count("::"),
            path,
        )
        self.paths = {}  # item id -> the paths it is public under, its name first
        self.aliases = set()  # the paths of hidden re-exports
        self.hidden_types = {}  # hidden type alias id -> its paths
        self.crates = set()  # the other crates whose types appear
        self.callers = {}  # code -> what it uses
        # What changes without a caller noticing.
        self.arguments = {}  # function -> the names of its arguments, and how much of each is `impl Trait`
        self.values = {}  # variant -> its value in JSON
        self.deprecated = set()  # variants that may go
        self.gates = {}  # path -> the features it needs
        self.required = {}  # builder -> the fields that its build() asks for
        self.setters = {}  # builder -> what its methods for required fields take and give
        self.demanded = {}  # a field that every reply has to have -> its type
        root = self.index[doc["root"]]
        self.walk(root, "::" + root["name"], set(), frozenset())
        for id, paths in list(self.paths.items()):
            paths.sort(key=order)
            if set(paths) <= self.aliases:
                del self.paths[id]
        for id, owns in self.hidden_types.items():
            aliased = self.index[id]["inner"]["type_alias"]["type"].get("resolved_path")
            if aliased and aliased["id"] in self.paths:
                self.paths[id] = sorted(owns, key=order)
        for id, paths in list(self.paths.items()):
            self.item(id, paths)
        for builder, fields in self.required.items():
            self.build(builder, sorted(map(raw, fields)))

    def names(self):
        return {path for paths in self.paths.values() for path in paths}

    def walk(self, module, path, seen, gates):
        if (module["id"], path) in seen:
            return
        seen.add((module["id"], path))
        for id in module["inner"]["module"]["items"]:
            item = self.index[id]
            needs = gates | features(item)
            use = item["inner"].get("use")
            target = self.index.get(use["id"]) if use else item
            if is_hidden(item):
                if (
                    use
                    and target
                    and not use["is_glob"]
                    and "module" not in target["inner"]
                ):
                    own = f"{path}::{raw(use['name'])}"
                    self.aliases.add(own)
                    self.paths.setdefault(target["id"], []).append(own)
                    self.gates[own.lstrip(":")] = needs | features(target)
                elif "type_alias" in item["inner"]:
                    own = f"{path}::{raw(item['name'])}"
                    self.hidden_types.setdefault(id, []).append(own)
                    self.gates[own.lstrip(":")] = needs
                continue
            if use and use["is_glob"]:
                if target and "module" in target["inner"]:
                    self.walk(target, path, seen, needs)
                continue
            own = f"{path}::{raw(use['name'] if use else item['name'])}"
            if target is None or target["crate_id"] != 0:
                self.add(own, f"() {{ use {own} as _; }}")
                self.gates[own.lstrip(":")] = needs
                continue
            self.paths.setdefault(target["id"], []).append(own)
            self.gates[own.lstrip(":")] = needs | features(target)
            if "module" in target["inner"]:
                self.walk(target, own, seen, needs | features(target))

    def gate(self, what, *items):
        self.gates[what.lstrip(":")] = frozenset().union(*map(features, items))

    def add(self, what, code):
        self.callers.setdefault(code, what.lstrip(":"))

    # Types, as a caller writes them. An elided lifetime is written as "elided".

    def path(self, path, this, elided):
        if path["id"] in self.paths:
            name = self.paths[path["id"]][0]
        else:
            summary = self.summaries.get(path["id"])
            if summary is None or summary["crate_id"] == 0:
                raise Unnameable
            crate, *rest = summary["path"]
            if crate in ("core", "alloc", "std"):
                name = f"::std::{rest[0]}::{rest[-1]}"
            else:
                crate = crate.replace("serde_core", "serde")
                self.crates.add(crate)
                written = path["path"].lstrip(":")
                module = [] if crate in FLAT_CRATES or len(rest) == 1 else rest[:1]
                name = "::" + (
                    written
                    if written.startswith(crate + "::")
                    else "::".join([crate, *module, rest[-1]])
                )
        return name + self.args(path["args"], this, elided)

    def args(self, args, this, elided):
        if not args:
            return ""
        if "parenthesized" in args:
            inputs, output = (
                args["parenthesized"]["inputs"],
                args["parenthesized"]["output"],
            )
            result = f" -> {self.type(output, this, None)}" if output else ""
            return f"({', '.join(self.type(t, this, None) for t in inputs)}){result}"
        parts = []
        for arg in args["angle_bracketed"]["args"]:
            if "lifetime" in arg:
                parts.append(lifetime(arg["lifetime"], elided))
            elif "type" in arg:
                parts.append(self.type(arg["type"], this, elided))
            else:
                parts.append(arg["const"]["expr"])
        for constraint in args["angle_bracketed"]["constraints"]:
            binding = constraint["binding"]
            if "equality" in binding:
                parts.append(
                    f"{constraint['name']} = {self.type(binding['equality']['type'], this, elided)}"
                )
            else:
                parts.append(
                    f"{constraint['name']}: {self.bounds(binding['constraint'], this, elided)}"
                )
        return f"<{', '.join(parts)}>" if parts else ""

    def bounds(self, bounds, this, elided=None):
        parts = []
        for bound in bounds:
            if "outlives" in bound:
                parts.append(lifetime(bound["outlives"], elided))
            elif "trait_bound" in bound:
                trait = bound["trait_bound"]
                maybe = "?" if trait["modifier"] == "maybe" else ""
                parts.append(
                    binder(trait) + maybe + self.path(trait["trait"], this, elided)
                )
        return " + ".join(parts)

    def type(self, type, this, elided=None):
        ((kind, of),) = type.items()
        inner = lambda t: self.type(t, this, elided)
        if kind == "resolved_path":
            return self.path(of, this, elided)
        if kind == "generic":
            return this if of == "Self" else of
        if kind == "primitive":
            return "!" if of == "never" else of
        if kind == "borrowed_ref":
            named = lifetime(of["lifetime"] or "'_", elided)
            return f"&{named} {'mut ' if of['is_mutable'] else ''}{inner(of['type'])}"
        if kind == "tuple":
            return f"({''.join(inner(t) + ', ' for t in of)})"
        if kind == "slice":
            return f"[{inner(of)}]"
        if kind == "array":
            return f"[{inner(of['type'])}; {of['len']}]"
        if kind == "impl_trait":
            return "impl " + self.bounds(of, this, elided)
        if kind == "dyn_trait":
            traits = [
                binder(t) + self.path(t["trait"], this, elided) for t in of["traits"]
            ]
            return f"(dyn {' + '.join(traits + ([of['lifetime']] if of['lifetime'] else []))})"
        if kind == "qualified_path" and of["trait"]:
            return (
                f"<{inner(of['self_type'])} as {self.path(of['trait'], this, elided)}>::{of['name']}"
                + self.args(of["args"], this, elided)
            )
        raise Unnameable

    def generics(self, *all, this=None, more=()):
        """The parameters, the where clause and the names of the type parameters."""
        params, where = list(more), []
        for generics in all:
            for param in generics["params"]:
                ((kind, of),) = param["kind"].items()
                if kind == "lifetime":
                    params.insert(0, param["name"])
                    where += [f"{param['name']}: {other}" for other in of["outlives"]]
                elif kind == "const":
                    params.append(
                        f"const {param['name']}: {self.type(of['type'], this)}"
                    )
                elif not of["is_synthetic"]:
                    params.append(f"{param['name']}: {self.bounds(of['bounds'], this)}")
            for predicate in generics["where_predicates"]:
                if bound := predicate.get("bound_predicate"):
                    type = self.type(bound["type"], this)
                    if not type.startswith("impl "):
                        where.append(
                            f"{binder(bound)}{type}: {self.bounds(bound['bounds'], this)}"
                        )
                elif bound := predicate.get("lifetime_predicate"):
                    where += [
                        f"{bound['lifetime']}: {other}" for other in bound["outlives"]
                    ]
        # What a type that holds a reference takes for granted.
        lifetimes = [param for param in params if param[0] == "'" and param != "'s"]
        where += [
            f"{name}: {lifetime}"
            for all_of in all
            for name in named(all_of)
            for lifetime in lifetimes
        ]
        return f"<{', '.join(params)}>", f" where {', '.join(where)}" if where else ""

    # The uses of each kind of item.

    def item(self, id, paths):
        item = self.index[id]
        ((kind, of),) = item["inner"].items()
        for path in paths:
            self.add(path, f"() {{ use {path} as _; }}")
        try:
            if kind in ("struct", "enum", "type_alias"):
                names = [param["name"] for param in of["generics"]["params"]]
                this = paths[0] + (f"<{', '.join(names)}>" if names else "")
                params, where = self.generics(of["generics"])
                getattr(self, kind)(item, of, paths[0], this, params, where)
                for path in paths[1:]:
                    other = path + this[len(paths[0]) :]
                    self.add(
                        path, f"{params}(x: {other}) -> {this}{where} {{ x }} // always"
                    )
                for impl in of.get("impls", []):
                    self.impl(self.index[impl], paths[0], of["generics"])
                self.defaults(of["generics"], paths[0])
            elif kind == "function":
                self.function(item, paths[0], paths[0], None, [])
            elif kind == "trait":
                self.trait(of, paths[0])
            elif kind == "constant":
                self.add(
                    paths[0],
                    f"() -> {self.type(of['type'], None, STATIC)} {{ {paths[0]} }}",
                )
        except Unnameable:
            pass

    def type_alias(self, item, of, path, this, params, where):
        self.add(
            path, f"{params}(x: {this}) -> {self.type(of['type'], this)}{where} {{ x }}"
        )

    def defaults(self, generics, path):
        defaults = [
            param["kind"].get("type", {}).get("default") for param in generics["params"]
        ]
        given = {**generics, "params": generics["params"][: defaults.count(None)]}
        names = [param["name"] for param in given["params"]]
        full = names + [self.type(default, None) for default in defaults if default]
        if any(defaults):
            params, where = self.generics(given)
            self.add(
                f"{path} (its default parameters)",
                f"{params}(x: {path}<{', '.join(names)}>) -> {path}<{', '.join(full)}>{where} {{ x }}",
            )

    def shown(self, ids):
        return [item for id in ids if not is_hidden(item := self.index[id])]

    def fields(self, kind):
        """The public fields of a struct or variant, and whether there are no others."""
        if isinstance(kind, str):
            return [], True
        ((shape, of),) = kind.items()
        ids, hidden = (
            (of, None in of)
            if shape == "tuple"
            else (of["fields"], of["has_stripped_fields"])
        )
        shown = self.shown(id for id in ids if id is not None)
        return shown, not hidden and len(shown) == len(ids)

    def struct(self, item, of, path, this, params, where):
        if listed := re.search(
            r"Required fields:(?:\n|$)(.*)", item["docs"] or "", re.S
        ):
            self.required[path.lstrip(":")] = set(re.findall(r"- `(.+)`", listed[1]))
        self.shape(item, of["kind"], path, this, params, where)

    def enum(self, item, of, path, this, params, where):
        variants = self.shown(of["variants"])
        for variant in variants:
            own = f"{path}::{variant['name']}"
            self.gate(own, variant)
            if variant["deprecation"]:
                self.deprecated.add(own.lstrip(":"))
            if value := re.search(
                r'Wire value: (.+)\.|`("\w+": "[^"]*")`', variant["docs"] or ""
            ):
                self.values[own.lstrip(":")] = value[1] or value[2]
            self.shape(
                variant, variant["inner"]["variant"]["kind"], own, this, params, where
            )
        if "non_exhaustive" not in item["attrs"]:
            arms = "".join(
                f"{path}::{variant['name']} {{ .. }} => (), " for variant in variants
            )
            self.add(
                f"{path} (a match without a _ arm)",
                f"{params}(x: {this}){where} {{ match x {{ {arms}}} }}",
            )

    def shape(self, item, kind, path, this, params, where):
        fields, whole = self.fields(kind)
        typed = []
        filled = {raw(field["name"]) for field in fields if self.has_default(field)}
        for field in fields:
            self.gate(f"{path}.{raw(field['name'])}", field)
            try:
                typed.append(
                    (
                        raw(field["name"]),
                        self.type(field["inner"]["struct_field"], this),
                    )
                )
            except Unnameable:
                whole = False
        for name, type in typed:
            may_lack = re.match(r"::std::option::Option<|::\w+::Nullable<", type)
            if "::types::" in path and not may_lack and name not in filled:
                self.demanded[f"{path}.{name}".lstrip(":")] = path
            read = (
                f"match x {{ {path} {{ {name}: value, .. }} => value, _ => todo!() }}"
            )
            self.add(
                f"{path}.{name}",
                f"<'s, {params[1:]}(x: &'s {this}) -> &'s {type}{where} {{ {read} }}",
            )
        if whole and "non_exhaustive" not in item["attrs"]:
            args = ", ".join(f"a{i}: {type}" for i, (_, type) in enumerate(typed))
            values = ", ".join(f"{name}: a{i}" for i, (name, _) in enumerate(typed))
            value = path if isinstance(kind, str) else f"{path} {{ {values} }}"
            self.add(path, f"{params}({args}) -> {this}{where} {{ {value} }}")

    def has_default(self, field):
        """Whether the field has #[wire(default = ...)], which rustdoc leaves out."""
        span = field["span"]
        if not span:
            return False
        above = source(self.crate / span["filename"])[: span["begin"][0] - 1]
        attributes = takewhile(
            lambda line: not re.match(r"\s*(///|pub\b)", line), reversed(above)
        )
        text = " ".join(reversed(list(attributes)))
        return re.search(r"\bwire\([^\]]*\bdefault = ", text) is not None

    def impl(self, item_of, path, own):
        impl = item_of["inner"]["impl"]
        trait = impl["trait"]
        name = trait and self.summaries[trait["id"]]["path"][-1]
        if impl["blanket_impl"] or impl["is_negative"] or name in UNSTABLE_TRAITS:
            return
        if impl["is_synthetic"] and name not in AUTO_TRAITS or is_hidden(item_of):
            return
        try:
            this = self.type(impl["for"], None, "'s")
            items = self.shown(impl["items"])
            if trait is None:
                for item in items:
                    self.gate(f"{path}::{item['name']}", item_of, item)
                    if "function" in item["inner"]:
                        self.function(
                            item,
                            f"{path}::{item['name']}",
                            f"<{this}>::{raw(item['name'])}",
                            this,
                            [impl["generics"]],
                        )
                    elif const := item["inner"].get("assoc_const"):
                        params, where = self.generics(impl["generics"], this=this)
                        type = self.type(const["type"], this, STATIC)
                        self.add(
                            f"{path}::{item['name']}",
                            f"{params}() -> {type}{where} {{ <{this}>::{item['name']} }}",
                        )
                return
            bound = self.path(trait, this, "'s")
            params, where = self.generics(impl["generics"], this=this, more=["'s"])
            if impl["is_synthetic"]:
                where += "".join(
                    f", {param}"
                    for param in self.generics(own)[0][1:-1].split(", ")
                    if ": " in param
                )
                where = re.sub("^,", " where", where)
            what = f"impl {bound} for {this}"
            self.gate(what, item_of)
            for item in items:
                if (alias := item["inner"].get("assoc_type")) and not alias["generics"][
                    "params"
                ]:
                    type = self.type(alias["type"], this, "'s")
                    of = f"<{this} as {bound}>::{item['name']}"
                    self.add(
                        f"{what}: {item['name']}",
                        f"{params}(x: &'s {of}) -> &'s {type}{where} {{ x }}",
                    )
            if name == "From":
                source = self.type(
                    trait["args"]["angle_bracketed"]["args"][0]["type"], this, "'s"
                )
                self.add(
                    what,
                    f"{params}(x: {source}) -> {this}{where} {{ <{this}>::from(x) }}",
                )
            elif name == "Default":
                self.add(what, f"{params}() -> {this}{where} {{ <{this}>::default() }}")
            else:
                types = "".join(name + ", " for name in named(impl["generics"]))
                check = f"fn is{params[:-1]}, This: ?Sized + {bound}>(){where} {{}} is::<{types}{this}>()"
                self.add(what, f"{params}(){where} {{ {check} }}")
        except Unnameable:
            pass

    def impls(self, type):
        item = self.index.get(type.get("resolved_path", {}).get("id"))
        of = item and next(iter(item["inner"].values()))
        return [self.index[id]["inner"]["impl"] for id in (of or {}).get("impls", [])]

    def sources(self, impls):
        found = []
        for impl in impls:
            if (
                impl["trait"]
                and impl["trait"]["path"] == "From"
                and not impl["blanket_impl"]
            ):
                try:
                    found.append(self.args(impl["trait"]["args"], None, None)[1:-1])
                except Unnameable:
                    pass
        return sorted(found)

    def argument(self, type, this, elided):
        """The type a caller passes, and a literal that stands for it."""
        bounds = type.get("impl_trait", [{}])
        trait = bounds[0].get("trait_bound", {}).get("trait")
        if trait and trait["path"] == "Into":
            target = trait["args"]["angle_bracketed"]["args"][0]["type"]
            name = self.type(target, this, elided)
            text = name == STRING or "&'_ str" in self.sources(self.impls(target))
            return name, '"x"' if text else LITERALS.get(name)
        if trait and trait["path"] == "IntoIterator" and len(bounds) == 1:
            binding = trait["args"]["angle_bracketed"]["constraints"][0]["binding"]
            if "equality" in binding:
                name, literal = self.argument(binding["equality"]["type"], this, elided)
                if not name.startswith("impl "):
                    return f"::std::vec::Vec<{name}>", literal and f"[{literal}]"
        return self.type(type, this, elided), None

    def setter(self, what, builder, name, args, output):
        self.setters.setdefault(builder, {})[name] = args, output
        if name == "build":
            return
        head = ", ".join(f"a{i}: {type}" for i, (type, _) in enumerate(args))
        start = f"<'s>({head}) -> ::{builder}<impl Sized> {{ ::{builder.removesuffix('Builder')}::builder().{name}"
        plain = ", ".join(f"a{i}" for i in range(len(args)))
        self.add(what, f"{start}({plain}) }} // always")
        if any(literal for _, literal in args):
            literals = (literal or f"a{i}" for i, (_, literal) in enumerate(args))
            self.add(f"{what} (with literals)", f"{start}({', '.join(literals)}) }}")

    def build(self, builder, fields):
        setters = self.setters.get(builder, {})
        if "build" not in setters:
            return
        what, built = f"::{builder}::build", "::" + builder.removesuffix("Builder")
        names = [
            name + "_" * (name == "build" or name not in setters) for name in fields
        ]
        if not all(len(setters.get(name, [[]])[0]) == 1 for name in names):
            return self.add(what, f"() {{}} // {what}")
        # Another method, such as add_message, may set a required field too.
        others = [
            (name, other)
            for name in names
            for other, (args, output) in setters.items()
            if other != name and len(args) == 1 and output == setters[name][1]
        ]
        for name, other in [(None, None), *others]:
            called = [other if each == name else each for each in names]
            types = (setters[each][0][0][0] for each in called)
            head = ", ".join(f"a{i}: {type}" for i, type in enumerate(types))
            calls = "".join(f".{each}(a{i})" for i, each in enumerate(called))
            self.add(
                what + (f" (after {other})" if other else ""),
                f"<'s>({head}) -> {built} {{ {built}::builder(){calls}.build() }} // always",
            )

    def function(self, item, what, path, this, outer, more=()):
        of = item["inner"]["function"]
        inputs = of["sig"]["inputs"]
        # Also for a function with a type that callers cannot name: its order counts too.
        self.arguments[what.lstrip(":")] = [
            (name, str(type).count("impl_trait")) for name, type in inputs
        ]
        try:
            lends = inputs and inputs[0][0] == "self" and "borrowed_ref" in inputs[0][1]
            args = [
                self.argument(type, this, "'s" if i == 0 or not lends else None)
                for i, (_, type) in enumerate(inputs)
            ]
            output = (
                self.type(of["sig"]["output"], this, "'s")
                if of["sig"]["output"]
                else "()"
            )
            params, where = self.generics(
                *outer, of["generics"], this=this, more=["'s", *more]
            )
        except Unnameable:
            return self.add(what, f"() {{}} // {what}")
        # The state of a builder may change its shape, so these start from builder().
        builder = (this or "").partition("<(")[0].lstrip(":")
        if builder in self.required and "<(" in this and inputs[0][0] == "self":
            return self.setter(what, builder, raw(item["name"]), args[1:], output)
        types = named(of["generics"])
        callee = path + (f"::<{', '.join(types)}>" if types else "")
        head = f"{params}({', '.join(f'a{i}: {type}' for i, (type, _) in enumerate(args))})"
        call = lambda values: f"{callee}({', '.join(values)})"
        plain = call(f"a{i}" for i in range(len(args)))
        if of["header"]["is_async"]:
            self.add(
                what, f"{head} -> impl Future<Output = {output}>{where} {{ {plain} }}"
            )
        else:
            self.add(what, f"{head} -> {output}{where} {{ {plain} }}")
        if any(literal for _, literal in args):
            literals = call(literal or f"a{i}" for i, (_, literal) in enumerate(args))
            self.add(f"{what} (with literals)", f"{head}{where} {{ {literals}; }}")
        if of["header"]["is_const"]:
            self.add(
                f"{what} (in a const fn)",
                f"() {{ const fn c{head} -> {output}{where} {{ {plain} }} }}",
            )
        if of["header"]["is_async"] or "impl " in output:
            # Whether a future is Send shows in no signature.
            head = re.sub(r"(\bimpl |[<,] ?[A-Z]\w*: )", r"\1Send + Sync + ", head)
            self.add(
                f"{what} (is Send)", f"{head}{where} {{ send({plain}) }} // always"
            )

    def trait(self, of, path):
        for id in of["implementations"]:
            impl = self.index.get(id)
            if (
                impl
                and impl["inner"]["impl"]["for"].get("resolved_path", {}).get("id")
                not in self.paths
            ):
                self.impl(impl, path, {"params": [], "where_predicates": []})
        names = [param["name"] for param in of["generics"]["params"]]
        bound = path + (f"<{', '.join(names)}>" if names else "")
        needed = []
        for item in self.shown(of["items"]):
            if function := item["inner"].get("function"):
                self.function(
                    item,
                    f"{path}::{item['name']}",
                    f"<This as {bound}>::{raw(item['name'])}",
                    "This",
                    [of["generics"]],
                    [f"This: {bound}"],
                )
                if not function["has_body"]:
                    params, where = self.generics(function["generics"], this="Self")
                    inputs = ", ".join(
                        f"{'self' if name == 'self' else '_'}: {self.type(type, 'Self')}"
                        for name, type in function["sig"]["inputs"]
                    )
                    output = (
                        self.type(function["sig"]["output"], "Self")
                        if function["sig"]["output"]
                        else "()"
                    )
                    body = (
                        "async { todo!() }" if output.startswith("impl ") else "todo!()"
                    )
                    needed.append(
                        f"fn {raw(item['name'])}{params}({inputs}) -> {output}{where} {{ {body} }}"
                    )
            elif "assoc_type" in item["inner"]:
                needed.append(
                    f"type {item['name']} = {'::std::fmt::Error' if item['name'] == 'Error' else '()'};"
                )
        params, where = self.generics(of["generics"], this="This")
        required = f"// {self.bounds(of['bounds'], 'Self')}"
        self.add(
            f"{path} (implemented)",
            f"() {{ {implementor(of)} impl{params} {bound} for This{where} {{ {' '.join(needed)} }} }} {required}",
        )
        if of["is_dyn_compatible"] and not names:
            self.add(f"{path} (as dyn)", f"(_: &dyn {path}) {{}} // always")


STATIC = "'static"
KEYWORDS = set(
    "abstract as async await become box break const continue do dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe unsized use virtual where while yield".split()
)


@cache
def source(file):
    return file.read_text(encoding="utf-8").split("\n")


def is_hidden(item):
    attrs = str(item["attrs"])
    return "#[doc(hidden)]" in attrs and "CfgAttrTrace" not in attrs


def implementor(trait):
    """A type that has only what the trait asks for, so that a new supertrait fails."""
    bounds = [
        bound["trait_bound"] for bound in trait["bounds"] if "trait_bound" in bound
    ]
    names = {bound["trait"]["path"].split("::")[-1] for bound in bounds}
    known = {"Clone", "Debug", "Send", "Sized", "Sync", "Unpin"}
    if names - known or trait["generics"]["where_predicates"]:
        return "#[derive(Clone, Debug)] struct This;"
    marker = {
        (False, False): "*const ()",
        (True, False): "::std::cell::Cell<()>",
        (False, True): "::std::sync::MutexGuard<'static, ()>",
        (True, True): "()",
    }["Send" in names, "Sync" in names]
    pinned = "" if "Unpin" in names else ", ::std::marker::PhantomPinned"
    derives = ", ".join(sorted(names & {"Clone", "Debug"}))
    return f"#[derive({derives})] struct This(::std::marker::PhantomData<{marker}>{pinned});"


def raw(name):
    return "r#" + name if name in KEYWORDS else name


def lifetime(name, elided):
    return (elided or name) if name == "'_" else name


def named(generics):
    """The type and const parameters that have a name."""
    kinds = (
        (param["name"], *next(iter(param["kind"].items())))
        for param in generics["params"]
    )
    return [
        name
        for name, kind, of in kinds
        if kind != "lifetime" and not of.get("is_synthetic")
    ]


def features(item):
    """What an item is under: cargo features, or the whole condition if it is more than all of some."""
    conditions = re.findall(r"CfgTrace\((.*?)\)\]", str(item["attrs"]))
    plain = lambda condition: not re.search(r"\b(Any|Not)\(", condition)
    names = lambda condition: re.findall(r'value: Some\("([^"]+)"', condition)
    return frozenset(
        name
        for condition in conditions
        for name in (
            names(condition)
            if plain(condition)
            else [
                re.sub(r"(, span: |, )\S+: \d+:\d+ \(#\d+\)", "", condition),
                *outright(condition),
            ]
        )
    )


def outright(condition):
    """The features that are under no any() or not(): a in all(feature = "a", not(unix))."""
    within = []
    for word in re.finditer(
        r'"feature", value: Some\("([^"]+)"\)|(\w*)\(|\)', condition
    ):
        if word[1] and not {"Any", "Not"} & set(within):
            yield word[1]
        elif word[2] is not None:
            within.append(word[2])
        elif word[0] == ")" and within:
            within.pop()


def binder(bound):
    names = [param["name"] for param in bound["generic_params"]]
    return f"for<{', '.join(names)}> " if names else ""


def cargo(*args, cwd, target):
    env = {
        **os.environ,
        "RUSTUP_TOOLCHAIN": RUST,
        "RUSTC_BOOTSTRAP": "1",
        "CARGO_TARGET_DIR": str(target),
    }
    return subprocess.run(
        ["cargo", *args], cwd=cwd, env=env, stdout=subprocess.PIPE, text=True
    )


def package(crate, work):
    """The crate's manifest, with the line of versions ("1", "0.12") of each crate that it is built with."""
    run = cargo(
        "metadata",
        "--locked",
        "--all-features",
        "--format-version=1",
        cwd=crate,
        target=work,
    )
    metadata = json.loads(run.stdout)
    root = metadata["resolve"]["root"]
    direct = next(
        node["dependencies"]
        for node in metadata["resolve"]["nodes"]
        if node["id"] == root
    )
    lines = {
        package["name"]: re.match(r"(0\.)*\d+", package["version"])[0]
        for package in sorted(
            metadata["packages"], key=lambda package: package["id"] in direct
        )
    }
    return {
        **next(package for package in metadata["packages"] if package["id"] == root),
        "lines": lines,
    }


def library(package):
    return next(
        target["name"] for target in package["targets"] if "lib" in target["kind"]
    )


def document(crate, work):
    """rustdoc's JSON for the crate."""
    flags = "-Zunstable-options --output-format=json --cap-lints=allow".split()
    flags.append("--document-hidden-items")
    if cargo(
        "rustdoc",
        "--locked",
        "--lib",
        "--all-features",
        "--",
        *flags,
        cwd=crate,
        target=work,
    ).returncode:
        sys.exit(f"rustdoc failed in {crate}")
    doc = work / "doc" / f"{library(package(crate, work))}.json"
    return json.loads(doc.read_text())


def failing(callers, crate, old, features, crates, work):
    """Those of the callers that do not compile against the crate, with the compiler's first word on each."""
    project = work / "callers"
    (project / "src").mkdir(parents=True, exist_ok=True)
    manifest = [
        "[package]",
        'name = "callers"',
        'edition = "2024"',
        "[workspace]",
        "[dependencies]",
    ]
    manifest.append(
        f"{old['name']} = {{ path = {json.dumps(str(crate))}, features = {json.dumps(sorted(features))} }}"
    )
    for name, requirement in requirements(old, crates).items():
        manifest.append(
            f'{name} = {{ version = "{requirement}", default-features = false }}'
        )
    (project / "Cargo.toml").write_text("\n".join(manifest))
    shutil.copy(crate / "Cargo.lock", project)
    failed, left = {}, list(callers)
    # The compiler stops between its passes, so again until nothing fails.
    while True:
        lines = [PRELUDE] + [f"fn c{i}{code}" for i, code in enumerate(left)]
        (project / "src" / "lib.rs").write_text("\n".join(lines))
        run = cargo(
            "check",
            "--offline",
            "--quiet",
            "--message-format=json",
            cwd=project,
            target=work,
        )
        if run.returncode == 0:
            return failed
        errors = {}
        for message in map(json.loads, run.stdout.splitlines()):
            error = message.get("message")
            if (
                error
                and error["level"] == "error"
                and message["target"]["name"] == "callers"
            ):
                for span in filter(lambda span: span["is_primary"], error["spans"]):
                    while span["expansion"]:
                        span = span["expansion"]["span"]
                    errors.setdefault(
                        left[span["line_start"] - 2], span["label"] or error["message"]
                    )
        if not errors:
            sys.exit(f"the callers could not be compiled against {crate}")
        failed.update(errors)
        left = [code for code in left if code not in errors]


def requirements(package, crates):
    return {
        name: line
        for name, line in package["lines"].items()
        if name.replace("-", "_") in crates
    }


def turns_on(package, feature):
    """The features that a feature turns on."""
    found, left = set(), [feature]
    while left:
        name = left.pop()
        if name in package["features"] and name not in found:
            found.add(name)
            left += package["features"][name]
    return {name for name in found if not is_passing([name])}


def is_passing(features):
    """Whether what needs the features may go in a minor release: one has another crate's version in its name."""
    return any(re.search(r"-\d+_\d+$", feature) for feature in features)


def silent(old, new, old_package, new_package):
    """What changes for callers although they compile."""
    # A function whose signature a caller cannot write has a use that always compiles.
    left = set(new.callers.values())
    for code, name in old.callers.items():
        is_gone = code.startswith("() {} //") and name not in left
        if is_gone and not is_passing(old.gates.get(name, [])):
            yield name, "it is gone"
    for name, arguments in old.arguments.items():
        now = new.arguments.get(name, [])
        if name in new.arguments and len(now) != len(arguments):
            yield name, f"it took {len(arguments)} arguments and takes {len(now)}"
        places = {argument: place for place, (argument, _) in enumerate(now)}
        for place, (argument, impls) in enumerate(arguments[: len(now)]):
            if places.get(argument, place) != place:
                yield name, f"{argument} {MOVED}"
            elif impls > now[place][1]:
                yield name, f"{argument} no longer takes what converts"
    for name, value in old.values.items():
        if value != new.values.get(name, value):
            yield name, f"it stands for {new.values[name]} in place of {value}"
    for builder, fields in old.required.items():
        for field in new.required.get(builder, fields) - fields:
            yield builder, f"build() now asks for {field}"
    for path, needs in old.gates.items():
        for feature in new.gates.get(path, needs) - needs:
            if not is_passing(needs):
                yield path, f"it now needs {feature}"
    # A server or a saved reply that is older than the crate does not have it.
    for field, path in new.demanded.items():
        is_new = field not in old.demanded and path in old.names()
        if is_new and f"{path}::new".lstrip(":") not in new.arguments:
            yield field, "older replies may lack it, so it needs an Option or a default"
    for feature in old_package["features"]:
        under = [path for path, needs in old.gates.items() if feature in needs]
        if is_passing([feature]) or (
            under and all(is_allowed(f"::{path}") for path in under)
        ):
            continue
        if feature not in new_package["features"]:
            yield f"feature {feature}", "it is gone"
        elif lost := turns_on(old_package, feature) - turns_on(new_package, feature):
            yield (
                f"feature {feature}",
                f"it no longer turns on {', '.join(sorted(lost))}",
            )


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    old_crate, new_crate = (Path(path).resolve() for path in sys.argv[1:])
    work = new_crate / "target" / "breaking-changes"
    install = [
        "rustup",
        "toolchain",
        "install",
        RUST,
        "--profile",
        "minimal",
        "--no-self-update",
    ]
    subprocess.run(install, check=True, stdout=subprocess.DEVNULL)
    # Both write a file of the same name, so each has a target folder of its own.
    with ThreadPoolExecutor() as pool:
        old_doc, new_doc = pool.map(
            document, (old_crate, new_crate), (work / "old", work)
        )
    old = Api(old_doc, old_crate, None)
    new = Api(new_doc, new_crate, old)
    old_package, new_package = package(old_crate, work), package(new_crate, work)
    before, after = (requirements(p, old.crates) for p in (old_package, new_package))
    moved = [
        f"::{name.replace('-', '_')}::"
        for name in before
        if before[name] != after.get(name)
    ]
    changed = [
        code
        for code in old.callers
        if code not in new.callers
        or code.endswith("// always")
        or any(crate in code for crate in moved)
    ]
    features, left = set(old_package["features"]), set(new_package["features"])
    never = failing(changed, old_crate, old_package, features, old.crates, work)
    usable = [code for code in changed if code not in never]
    errors = failing(usable, new_crate, old_package, features & left, old.crates, work)
    gone = {old.callers[code] for code in errors if code.startswith("() { use ")}
    broken = {
        (
            what,
            " ".join(error.split()),
            is_allowed(code)
            or is_passing(old.gates.get(what, []))
            # A path that new.gates lacks is gone from the crate.
            or (what in old.deprecated and what not in new.gates),
        )
        for code, error in errors.items()
        # Not what only uses something that is gone.
        for what in [old.callers[code]]
        if what in gone or not gone & set(paths(code))
    }
    known = {what for what, *_ in broken} | gone
    for what, problem in silent(old, new, old_package, new_package):
        # The typed call may break while the one with literals still compiles.
        literals = f"{what} (with literals)"
        is_swap = problem.endswith(MOVED) and literals in old.callers.values()
        if what not in known or (is_swap and literals not in known):
            allowed = is_allowed(f"::{what}") and not problem.endswith(MOVED)
            broken.add((what, problem, allowed))
    print(
        f"{len(old.callers)} uses of the API, {len(usable)} compiled again, {len(errors)} broken"
    )
    if never:
        print("Not checked:", ", ".join(sorted({old.callers[code] for code in never})))
    for allowed in (True, False):
        if found := sorted(row[:2] for row in broken if row[2] == allowed):
            print(
                f"\n{'Allowed in a minor release' if allowed else 'Breaking changes'}:"
            )
            print("\n".join(f"  {what}: {problem}" for what, problem in found))
    if broken:
        print(
            "\nEvery break above fails the check, also one that a minor release allows."
        )
        sys.exit(1)


def is_allowed(code):
    """What is in beta may change in a minor release. A stable variant named Beta is not in beta."""
    return re.search(r"\bbeta::|::beta as|::platforms::\w+::Beta\b", code) is not None


def paths(code):
    """The paths in a caller, and what they start with."""
    for path in re.findall(r"::(\w+(?:::(?:r#)?\w+)*)", code):
        segments = path.split("::")
        yield from ("::".join(segments[:end]) for end in range(2, len(segments) + 1))


if __name__ == "__main__":
    main()
