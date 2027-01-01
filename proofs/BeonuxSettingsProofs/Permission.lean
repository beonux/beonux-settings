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
  | vpnOff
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

/-- The rule: nothing from elsewhere, and at the screen a password for all but to connect a VPN. For their
own security keys, and to disconnect a VPN, a person gives their own password. -/
def answer : Action → Place → Answer
  | _, .elsewhere => .no
  | _, .inactive => .no
  | .vpnSwitch, .atTheScreen => .yes
  | .securityKey, .atTheScreen => .yourself
  | .vpnOff, .atTheScreen => .yourself
  | _, .atTheScreen => .administrator

/-- From another computer nothing changes. -/
theorem nothing_from_elsewhere (a : Action) : answer a .elsewhere = .no := by
  cases a <;> rfl

/-- A session that is not on the screen changes nothing. -/
theorem nothing_while_inactive (a : Action) : answer a .inactive = .no := by
  cases a <;> rfl

/-- Without a password only to connect a VPN goes through, and only at the screen. -/
theorem free_only_for_the_switch (a : Action) (p : Place) (h : answer a p = .yes) :
    a = .vpnSwitch ∧ p = .atTheScreen := by
  cases a <;> cases p <;> simp_all [answer]

/-- A person changes their own security keys with their own password, and never without one. -/
theorem own_keys_ask : answer .securityKey .atTheScreen = .yourself := rfl

/-- To disconnect a VPN asks for their own password too, so no program does it unseen. -/
theorem vpn_off_asks : answer .vpnOff .atTheScreen = .yourself := rfl

/-- Every other change at the screen asks for an administrator. -/
theorem others_ask (a : Action) (h : a ≠ .vpnSwitch) (k : a ≠ .securityKey) (v : a ≠ .vpnOff) : answer a .atTheScreen = .administrator := by
  cases a <;> simp_all [answer]

end BeonuxSettingsProofs.Permission
