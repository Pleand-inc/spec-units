module unitLife {
  const REFUSES_A_SECOND_START: bool
  const REFUSES_THE_SHARED_BRANCHES: bool
  const APPLIES_ONLY_THE_CHECKED: bool
  const APPLIES_ONLY_THE_UNCHANGED: bool

  type Act = { command: str, name: str, part: str, accepted: bool }

  pure val NAMES: Set[str] = Set("first", "second")
  pure val BRANCHES: Set[str] = Set("feat/first", "feat/second", "develop", "main")
  pure val SHARED: Set[str] = Set("develop", "main")
  pure val ERASED: Set[str] = Set("delta", "tasks")
  pure val NEEDED: Set[str] = Set("proposal", "design", "delta")

  var branch: str
  var open: str -> Set[str]
  var changed: Set[str]
  var filed: Set[str]
  var appliedUnchecked: bool
  var last: Act

  pure def passes(parts: Set[str]): bool =
    NEEDED.subseteq(parts) and not("tasks".in(parts))

  pure def leaving(units: str -> Set[str], name: str): str -> Set[str] =
    units.keys().exclude(Set(name)).mapBy(other => units.get(other))

  def checked: bool = open.keys().forall(name => passes(open.get(name)))

  action init = all {
    branch' = "feat/first",
    open' = Map(),
    changed' = Set(),
    filed' = Set(),
    appliedUnchecked' = false,
    last' = { command: "begin", name: "", part: "", accepted: true },
  }

  action start(name: str): bool = {
    val accepted = and {
      REFUSES_THE_SHARED_BRANCHES implies not(branch.in(SHARED)),
      REFUSES_A_SECOND_START implies open.keys() == Set(),
    }
    all {
      open' = if (accepted) open.put(name, Set()) else open,
      changed' = if (accepted) changed.exclude(Set(name)) else changed,
      branch' = branch,
      filed' = filed,
      appliedUnchecked' = appliedUnchecked,
      last' = { command: "start", name: name, part: "", accepted: accepted },
    }
  }

  action write(name: str, part: str): bool = all {
    name.in(open.keys()),
    not(part.in(open.get(name))),
    open' = open.put(name, open.get(name).union(Set(part))),
    changed' = changed,
    branch' = branch,
    filed' = filed,
    appliedUnchecked' = appliedUnchecked,
    last' = { command: "write", name: name, part: part, accepted: true },
  }

  action erase(name: str, part: str): bool = all {
    name.in(open.keys()),
    part.in(open.get(name)),
    open' = open.put(name, open.get(name).exclude(Set(part))),
    changed' = changed,
    branch' = branch,
    filed' = filed,
    appliedUnchecked' = appliedUnchecked,
    last' = { command: "erase", name: name, part: part, accepted: true },
  }

  action drift = all {
    open.keys() != Set(),
    changed' = open.keys(),
    open' = open,
    branch' = branch,
    filed' = filed,
    appliedUnchecked' = appliedUnchecked,
    last' = { command: "drift", name: "", part: "", accepted: true },
  }

  action switch(other: str): bool = all {
    other != branch,
    branch' = other,
    open' = open,
    changed' = changed,
    filed' = filed,
    appliedUnchecked' = appliedUnchecked,
    last' = { command: "switch", name: other, part: "", accepted: true },
  }

  action check = all {
    open' = open,
    changed' = changed,
    branch' = branch,
    filed' = filed,
    appliedUnchecked' = appliedUnchecked,
    last' = { command: "check", name: "", part: "", accepted: checked },
  }

  action apply(name: str): bool = {
    val accepted = and {
      name.in(open.keys()),
      not(name.in(filed)),
      APPLIES_ONLY_THE_CHECKED implies checked,
      APPLIES_ONLY_THE_UNCHANGED implies not(name.in(changed)),
    }
    all {
      open' = if (accepted) leaving(open, name) else open,
      filed' = if (accepted) filed.union(Set(name)) else filed,
      changed' =
        if (accepted) changed.union(open.keys()).exclude(Set(name)) else changed,
      branch' = branch,
      appliedUnchecked' = (appliedUnchecked or (accepted and not(checked))),
      last' = { command: "apply", name: name, part: "", accepted: accepted },
    }
  }

  action step = any {
    nondet name = NAMES.oneOf()
    start(name),
    nondet name = NAMES.oneOf()
    write(name, "proposal"),
    nondet name = NAMES.oneOf()
    write(name, "design"),
    nondet name = NAMES.oneOf()
    write(name, "delta"),
    nondet name = NAMES.oneOf()
    write(name, "tasks"),
    nondet name = NAMES.oneOf()
    nondet part = ERASED.oneOf()
    erase(name, part),
    drift,
    nondet other = BRANCHES.oneOf()
    switch(other),
    check,
    nondet name = NAMES.oneOf()
    apply(name),
  }

  val safe: bool = and {
    open.keys().size() <= 1,
    not(appliedUnchecked),
  }
}

module asBuilt {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true
  ).*
}

module secondStartTaken {
  import unitLife(
    REFUSES_A_SECOND_START = false,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true
  ).*
}

module sharedBranchTaken {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = false,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true
  ).*
}

module uncheckedApplied {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = false,
    APPLIES_ONLY_THE_UNCHANGED = true
  ).*
}

module changedApplied {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = false
  ).*
}
