"""Every icon by its name: what draws it, and which group of the sheets it shows in."""

ICONS = {}
GROUPS = {}


def icon(name, group):
    """Registers the decorated function (no arguments, returns the icon's parts) as `name`."""
    def wrap(draw):
        if name in ICONS:
            raise ValueError(f"two icons named {name}")
        ICONS[name] = draw
        GROUPS.setdefault(group, []).append(name)
        return draw
    return wrap
