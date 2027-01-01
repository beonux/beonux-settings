/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau
  SPDX-License-Identifier: MIT OR Apache-2.0

  Who may change the system through System Settings. The rules are in
  usr/share/polkit-1/actions/org.beonux.settings.policy, and tests/test_settings.py
  holds the actions and their answers here and there together.
-/

namespace BeonuxSettingsProofs.Permission

/-- What the helper changes. -/
inductive Action where
  | people
  | administrator
  | peopleRemove
  | vpn
  | vpnSwitch
  | names
  | securityKey
  | computerName
  | language
  | keyboard
  | version
  deriving DecidableEq, Repr

/-- Where the person who asks is. -/
inductive Place where
  | elsewhere
  | inactive
  | atTheScreen
  deriving DecidableEq, Repr

/-- The answer to a request. -/
inductive Answer where
  | no
  | administrator
  | yourself
  | yes
  deriving DecidableEq, Repr

/-- The rule: nothing from elsewhere, and at the screen a password for all but the switch of a VPN. For their
own security keys a person gives their own password, as those open nothing but their own account. -/
def answer : Action → Place → Answer
  | _, .elsewhere => .no
  | _, .inactive => .no
  | .vpnSwitch, .atTheScreen => .yes
  | .securityKey, .atTheScreen => .yourself
  | _, .atTheScreen => .administrator

/-- From another computer nothing changes. -/
theorem nothing_from_elsewhere (a : Action) : answer a .elsewhere = .no := by
  cases a <;> rfl

/-- A session that is not on the screen changes nothing. -/
theorem nothing_while_inactive (a : Action) : answer a .inactive = .no := by
  cases a <;> rfl

/-- Without a password only the switch of a VPN goes through, and only at the screen. -/
theorem free_only_for_the_switch (a : Action) (p : Place) (h : answer a p = .yes) :
    a = .vpnSwitch ∧ p = .atTheScreen := by
  cases a <;> cases p <;> simp_all [answer]

/-- A person changes their own security keys with their own password, and never without one. -/
theorem own_keys_ask : answer .securityKey .atTheScreen = .yourself := rfl

/-- Every other change at the screen asks for an administrator. -/
theorem others_ask (a : Action) (h : a ≠ .vpnSwitch) (k : a ≠ .securityKey) : answer a .atTheScreen = .administrator := by
  cases a <;> simp_all [answer]

end BeonuxSettingsProofs.Permission
