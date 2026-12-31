module unitLife {
  const REFUSES_A_SECOND_START: bool
  const REFUSES_THE_SHARED_BRANCHES: bool
  const APPLIES_ONLY_THE_CHECKED: bool
  const APPLIES_ONLY_THE_UNCHANGED: bool
  const APPLIES_ONLY_THE_SETTLED: bool
  const KEEPS_ONE_FINDING_A_REQUIREMENT: bool

  type Act = { command: str, name: str, part: str, accepted: bool }

  pure val NAMES: Set[str] = Set("first", "second")
  pure val REQUIREMENTS: Set[str] = Set("greets", "leaves")
  pure val KINDS: Set[str] = Set("broken", "waiting")
  pure val BRANCHES: Set[str] = Set("feat/first", "feat/second", "develop", "main")
  pure val SHARED: Set[str] = Set("develop", "main")
  pure val ERASED: Set[str] = Set("delta", "tasks")
  pure val NEEDED: Set[str] = Set("proposal", "design", "delta")

  var branch: str
  var open: str -> Set[str]
  var changed: Set[str]
  var filed: Set[str]
  var startedOnShared: bool
  var appliedUnchecked: bool
  var appliedChanged: bool
  var last: Act
  var broken: Set[str]
  var waiting: Set[str]
  var appliedBroken: bool
  var secondFinding: bool

  pure def passes(parts: Set[str]): bool =
    NEEDED.subseteq(parts) and not("tasks".in(parts))

  pure def touchedBy(name: str): Set[str] =
    if (name == "first") Set("greets") else Set("leaves")

  action findingsStay = all {
    broken' = broken,
    waiting' = waiting,
    appliedBroken' = appliedBroken,
    secondFinding' = secondFinding,
  }

  action unitsStay = all {
    branch' = branch,
    open' = open,
    changed' = changed,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
  }

  pure def leaving(units: str -> Set[str], name: str): str -> Set[str] =
    units.keys().exclude(Set(name)).mapBy(other => units.get(other))

  def checked: bool = open.keys().forall(name => passes(open.get(name)))

  action init = all {
    branch' = "feat/first",
    open' = Map(),
    changed' = Set(),
    filed' = Set(),
    startedOnShared' = false,
    appliedUnchecked' = false,
    appliedChanged' = false,
    last' = { command: "begin", name: "", part: "", accepted: true },
    broken' = Set(),
    waiting' = Set(),
    appliedBroken' = false,
    secondFinding' = false,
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
      startedOnShared' = (startedOnShared or (accepted and branch.in(SHARED))),
      appliedUnchecked' = appliedUnchecked,
      appliedChanged' = appliedChanged,
      last' = { command: "start", name: name, part: "", accepted: accepted },
      findingsStay,
    }
  }

  action write(name: str, part: str): bool = all {
    name.in(open.keys()),
    not(part.in(open.get(name))),
    open' = open.put(name, open.get(name).union(Set(part))),
    changed' = changed,
    branch' = branch,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
    last' = { command: "write", name: name, part: part, accepted: true },
    findingsStay,
  }

  action erase(name: str, part: str): bool = all {
    name.in(open.keys()),
    part.in(open.get(name)),
    open' = open.put(name, open.get(name).exclude(Set(part))),
    changed' = changed,
    branch' = branch,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
    last' = { command: "erase", name: name, part: part, accepted: true },
    findingsStay,
  }

  action drift = all {
    open.keys() != Set(),
    changed' = open.keys(),
    open' = open,
    branch' = branch,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
    last' = { command: "drift", name: "", part: "", accepted: true },
    findingsStay,
  }

  action rebase(name: str): bool = {
    val accepted = name.in(open.keys())
    all {
      changed' = if (accepted) changed.exclude(Set(name)) else changed,
      open' = open,
      branch' = branch,
      filed' = filed,
      startedOnShared' = startedOnShared,
      appliedUnchecked' = appliedUnchecked,
      appliedChanged' = appliedChanged,
      last' = { command: "rebase", name: name, part: "", accepted: accepted },
      findingsStay,
    }
  }

  action switch(other: str): bool = all {
    other != branch,
    branch' = other,
    open' = open,
    changed' = changed,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
    last' = { command: "switch", name: other, part: "", accepted: true },
    findingsStay,
  }

  action check = all {
    open' = open,
    changed' = changed,
    branch' = branch,
    filed' = filed,
    startedOnShared' = startedOnShared,
    appliedUnchecked' = appliedUnchecked,
    appliedChanged' = appliedChanged,
    last' = { command: "check", name: "", part: "", accepted: checked },
    findingsStay,
  }

  action find(requirement: str, kind: str): bool = {
    val known = requirement.in(broken.union(waiting))
    all {
      broken' = if (kind == "broken") broken.union(Set(requirement)) else broken,
      waiting' = if (kind == "waiting") waiting.union(Set(requirement)) else waiting,
      secondFinding' = (secondFinding or (known and not(KEEPS_ONE_FINDING_A_REQUIREMENT))),
      appliedBroken' = appliedBroken,
      unitsStay,
      last' = { command: "find", name: requirement, part: kind, accepted: true },
    }
  }

  action settle(name: str, requirement: str): bool = all {
    name.in(open.keys()),
    requirement.in(touchedBy(name)),
    requirement.in(broken),
    broken' = broken.exclude(Set(requirement)),
    waiting' = waiting,
    appliedBroken' = appliedBroken,
    secondFinding' = secondFinding,
    unitsStay,
    last' = { command: "settle", name: name, part: requirement, accepted: true },
  }

  action close(requirement: str): bool = all {
    requirement.in(waiting),
    waiting' = waiting.exclude(Set(requirement)),
    broken' = broken,
    appliedBroken' = appliedBroken,
    secondFinding' = secondFinding,
    unitsStay,
    last' = { command: "close", name: requirement, part: "", accepted: true },
  }

  action apply(name: str): bool = {
    val unsettled = touchedBy(name).intersect(broken) != Set()
    val accepted = and {
      name.in(open.keys()),
      not(name.in(filed)),
      APPLIES_ONLY_THE_CHECKED implies checked,
      APPLIES_ONLY_THE_UNCHANGED implies not(name.in(changed)),
      APPLIES_ONLY_THE_SETTLED implies not(unsettled),
    }
    all {
      open' = if (accepted) leaving(open, name) else open,
      filed' = if (accepted) filed.union(Set(name)) else filed,
      changed' =
        if (accepted) changed.union(open.keys()).exclude(Set(name)) else changed,
      branch' = branch,
      startedOnShared' = startedOnShared,
      appliedUnchecked' = (appliedUnchecked or (accepted and not(checked))),
      appliedChanged' = (appliedChanged or (accepted and name.in(changed))),
      last' = { command: "apply", name: name, part: "", accepted: accepted },
      appliedBroken' = (appliedBroken or (accepted and unsettled)),
      broken' = broken,
      waiting' = waiting,
      secondFinding' = secondFinding,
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
    nondet name = NAMES.oneOf()
    rebase(name),
    nondet other = BRANCHES.oneOf()
    switch(other),
    check,
    nondet name = NAMES.oneOf()
    apply(name),
    nondet requirement = REQUIREMENTS.oneOf()
    nondet kind = KINDS.oneOf()
    find(requirement, kind),
    nondet name = NAMES.oneOf()
    nondet requirement = REQUIREMENTS.oneOf()
    settle(name, requirement),
    nondet requirement = REQUIREMENTS.oneOf()
    close(requirement),
  }

  val safe: bool = and {
    open.keys().size() <= 1,
    not(startedOnShared),
    not(appliedUnchecked),
    not(appliedChanged),
    not(appliedBroken),
    not(secondFinding),
  }

  run oneStarted = init.then(start("first"))

  run oneWhole =
    oneStarted
      .then(write("first", "proposal"))
      .then(write("first", "design"))
      .then(write("first", "delta"))

  run oneOnAShared = init.then(switch("develop")).then(start("first"))

  run oneChanged = oneWhole.then(drift)
}

module asBuilt {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run wholeUnitIsAppliedTest =
    oneWhole
      .then(check)
      .expect(last.accepted)
      .then(apply("first"))
      .expect(last.accepted and open.keys() == Set() and filed == Set("first") and safe)

  run secondStartIsRefusedTest =
    oneStarted
      .then(start("second"))
      .expect(not(last.accepted) and open.keys() == Set("first") and safe)

  run startOnASharedBranchIsRefusedTest =
    oneOnAShared.expect(not(last.accepted) and open.keys() == Set() and safe)

  run unitThatFailsTheCheckIsNotAppliedTest =
    oneStarted
      .then(apply("first"))
      .expect(not(last.accepted) and filed == Set() and safe)

  run unitWithTasksIsNotAppliedTest =
    oneWhole
      .then(write("first", "tasks"))
      .then(apply("first"))
      .expect(not(last.accepted) and filed == Set() and safe)

  run unitWhoseRequirementChangedIsNotAppliedTest =
    oneChanged
      .then(apply("first"))
      .expect(not(last.accepted) and filed == Set() and safe)

  run changedUnitIsAppliedAfterItsRebaseTest =
    oneChanged
      .then(rebase("first"))
      .expect(last.accepted and safe)
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and safe)

  run unitChangedAfterItsRebaseIsNotAppliedTest =
    oneChanged
      .then(rebase("first"))
      .expect(last.accepted and safe)
      .then(drift)
      .then(apply("first"))
      .expect(not(last.accepted) and filed == Set() and safe)

  run rebaseWithNoOpenUnitIsRefusedTest =
    init
      .then(rebase("first"))
      .expect(not(last.accepted) and open.keys() == Set() and safe)

  run unitWithABrokenFindingOnItsRequirementIsNotAppliedTest =
    oneWhole
      .then(find("greets", "broken"))
      .then(apply("first"))
      .expect(not(last.accepted) and filed == Set() and broken == Set("greets") and safe)

  run unitIsAppliedAfterItSettledItsFindingTest =
    oneWhole
      .then(find("greets", "broken"))
      .then(settle("first", "greets"))
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and broken == Set() and safe)

  run unitIsAppliedOverABrokenFindingOfAnotherRequirementTest =
    oneWhole
      .then(find("leaves", "broken"))
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and broken == Set("leaves") and safe)

  run unitIsAppliedOverAWaitingFindingOfItsRequirementTest =
    oneWhole
      .then(find("greets", "waiting"))
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and waiting == Set("greets") and safe)

  run unitSettlesNoFindingOfARequirementItDoesNotTouchTest =
    oneWhole
      .then(find("leaves", "broken"))
      .then(settle("first", "leaves").fail())

  run secondSightingAddsNoFindingTest =
    init
      .then(find("leaves", "broken"))
      .then(find("leaves", "waiting"))
      .expect(broken == Set("leaves") and waiting == Set("leaves") and safe)

  run waitingFindingLeavesWhenItIsClosedTest =
    init
      .then(find("leaves", "waiting"))
      .then(close("leaves"))
      .expect(waiting == Set() and safe)
}

module secondStartTaken {
  import unitLife(
    REFUSES_A_SECOND_START = false,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run secondStartLeavesTwoOpenUnitsTest =
    oneStarted
      .then(start("second"))
      .expect(last.accepted and open.keys() == Set("first", "second") and not(safe))
}

module sharedBranchTaken {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = false,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run startOnASharedBranchIsTakenTest =
    oneOnAShared.expect(last.accepted and startedOnShared and not(safe))
}

module uncheckedApplied {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = false,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run unitThatFailsTheCheckIsAppliedTest =
    oneStarted
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and appliedUnchecked and not(safe))
}

module changedApplied {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = false,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run unitWhoseRequirementChangedIsAppliedTest =
    oneChanged
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and appliedChanged and not(safe))
}

module brokenApplied {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = false,
    KEEPS_ONE_FINDING_A_REQUIREMENT = true
  ).*

  run unitWithABrokenFindingOnItsRequirementIsAppliedTest =
    oneWhole
      .then(find("greets", "broken"))
      .then(apply("first"))
      .expect(last.accepted and filed == Set("first") and appliedBroken and not(safe))
}

module secondFindingKept {
  import unitLife(
    REFUSES_A_SECOND_START = true,
    REFUSES_THE_SHARED_BRANCHES = true,
    APPLIES_ONLY_THE_CHECKED = true,
    APPLIES_ONLY_THE_UNCHANGED = true,
    APPLIES_ONLY_THE_SETTLED = true,
    KEEPS_ONE_FINDING_A_REQUIREMENT = false
  ).*

  run secondSightingAddsAFindingTest =
    init
      .then(find("leaves", "broken"))
      .then(find("leaves", "waiting"))
      .expect(secondFinding and not(safe))
}
