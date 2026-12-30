"""Frozen-world steps: exactly N ticks. wait() counts ticks the game may run on between two steps, so a check that depends on
the number of ticks runs them frozen instead (the pattern in mods/rustyrails/gen_scenarios_tracks.py)."""


def _command(line):
    return {"ctl": ["command", line], "at": [0, 0, 0]}


def _flat(steps):
    for step in steps:
        if isinstance(step, list):
            yield from _flat(step)
        else:
            yield step


def stepped(ticks):
    """`ticks` ticks of a frozen world, with a query per tick. A query takes about a tick, and a command that comes before the
    step has ended cuts it short."""
    return [_command(f"tick step {ticks}"), *[_command("tick query") for _ in range(ticks)]]


def frozen(setup, ticks, *checks):
    """Freezes the world, runs `setup` (a list of steps), exactly `ticks` ticks, then the checks, then unfreezes. The unfreeze
    is the last step. Never put wait() in it: it hangs while frozen."""
    return [_command("tick freeze"), *_flat([setup]), *stepped(ticks), *_flat(checks), _command("tick unfreeze")]
