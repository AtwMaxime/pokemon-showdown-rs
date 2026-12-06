use crate::side::*;
use crate::Battle;

impl Side {

    /// Process a choice command
    /// Equivalent to side.ts choose()
    //
    // 	choose(input: string) {
    // 		if (!this.requestState) {
    // 			return this.emitChoiceError(
    // 				this.battle.ended ? `Can't do anything: The game is over` : `Can't do anything: It's not your turn`
    // 			);
    // 		}
    //
    // 		if (this.choice.cantUndo) {
    // 			return this.emitChoiceError(`Can't undo: A trapping/disabling effect would cause undo to leak information`);
    // 		}
    //
    // 		this.clearChoice();
    //
    // 		const choiceStrings = (input.startsWith('team ') ? [input] : input.split(','));
    //
    // 		if (choiceStrings.length > this.active.length) {
    // 			return this.emitChoiceError(
    // 				`Can't make choices: You sent choices for ${choiceStrings.length} Pokémon, but this is a ${this.battle.gameType} game!`
    // 			);
    // 		}
    //
    // 		for (const choiceString of choiceStrings) {
    // 			let [choiceType, data] = Utils.splitFirst(choiceString.trim(), ' ');
    // 			data = data.trim();
    // 			if (choiceType === 'testfight') {
    // 				choiceType = 'move';
    // 				data = 'testfight';
    // 			}
    //
    // 			switch (choiceType) {
    // 			case 'move':
    // 				const original = data;
    // 				const error = () => this.emitChoiceError(`Conflicting arguments for "move": ${original}`);
    // 				let targetLoc: number | undefined;
    // 				let event: 'mega' | 'megax' | 'megay' | 'zmove' | 'ultra' | 'dynamax' | 'terastallize' | '' = '';
    // 				while (true) {
    // 					// If data ends with a number, treat it as a target location.
    // 					// We need to special case 'Conversion 2' so it doesn't get
    // 					// confused with 'Conversion' erroneously sent with the target
    // 					// '2' (since Conversion targets 'self', targetLoc can't be 2).
    // 					if (/\s(?:-|\+)?[1-3]$/.test(data) && toID(data) !== 'conversion2') {
    // 						if (targetLoc !== undefined) return error();
    // 						targetLoc = parseInt(data.slice(-2));
    // 						data = data.slice(0, -2).trim();
    // 					} else if (data.endsWith(' mega')) {
    // 						if (event) return error();
    // 						event = 'mega';
    // 						data = data.slice(0, -5);
    // 					} else if (data.endsWith(' megax')) {
    // 						if (event) return error();
    // 						event = 'megax';
    // 						data = data.slice(0, -6);
    // 					} else if (data.endsWith(' megay')) {
    // 						if (event) return error();
    // 						event = 'megay';
    // 						data = data.slice(0, -6);
    // 					} else if (data.endsWith(' zmove')) {
    // 						if (event) return error();
    // 						event = 'zmove';
    // 						data = data.slice(0, -6);
    // 					} else if (data.endsWith(' ultra')) {
    // 						if (event) return error();
    // 						event = 'ultra';
    // 						data = data.slice(0, -6);
    // 					} else if (data.endsWith(' dynamax')) {
    // 						if (event) return error();
    // 						event = 'dynamax';
    // 						data = data.slice(0, -8);
    // 					} else if (data.endsWith(' gigantamax')) {
    // 						if (event) return error();
    // 						event = 'dynamax';
    // 						data = data.slice(0, -11);
    // 					} else if (data.endsWith(' max')) {
    // 						if (event) return error();
    // 						event = 'dynamax';
    // 						data = data.slice(0, -4);
    // 					} else if (data.endsWith(' terastal')) {
    // 						if (event) return error();
    // 						event = 'terastallize';
    // 						data = data.slice(0, -9);
    // 					} else if (data.endsWith(' terastallize')) {
    // 						if (event) return error();
    // 						event = 'terastallize';
    // 						data = data.slice(0, -13);
    // 					} else {
    // 						break;
    // 					}
    // 				}
    // 				if (!this.chooseMove(data, targetLoc, event)) return false;
    // 				break;
    // 			case 'switch':
    // 				this.chooseSwitch(data);
    // 				break;
    // 			case 'shift':
    // 				if (data) return this.emitChoiceError(`Unrecognized data after "shift": ${data}`);
    // 				if (!this.chooseShift()) return false;
    // 				break;
    // 			case 'team':
    // 				if (!this.chooseTeam(data)) return false;
    // 				break;
    // 			case 'pass':
    // 			case 'skip':
    // 				if (data) return this.emitChoiceError(`Unrecognized data after "pass": ${data}`);
    // 				if (!this.choosePass()) return false;
    // 				break;
    // 			case 'auto':
    // 			case 'default':
    // 				this.autoChoose();
    // 				break;
    // 			default:
    // 				this.emitChoiceError(`Unrecognized choice: ${choiceString}`);
    // 				break;
    // 			}
    // 		}
    //
    // 		return !this.choice.error;
    // 	}
    //
    pub fn choose(&mut self, battle: &mut Battle, input: &str) -> Result<bool, String> {
        if self.request_state == RequestState::None {
            let msg = if battle.ended {
                "Can't do anything: The game is over".to_string()
            } else {
                "Can't do anything: It's not your turn".to_string()
            };
            return Err(msg);
        }

        // JS: if (this.choice.cantUndo) return this.emitChoiceError(...)
        if self.choice.cant_undo {
            return Err(
                "Can't undo: A trapping/disabling effect would cause undo to leak information".to_string(),
            );
        }

        // JS: this.clearChoice();
        // Every call is a complete choice. Without this, a rejected choice left its
        // partial actions behind and the next attempt was appended to them.
        self.clear_choice(battle.request_state);

        let input = input.trim();
        if input.is_empty() {
            return Err("Empty choice".to_string());
        }

        // JS: const choiceStrings = (input.startsWith('team ') ? [input] : input.split(','));
        let choice_strings: Vec<&str> = if input.starts_with("team ") {
            vec![input]
        } else {
            input.split(',').collect()
        };

        // JS: if (choiceStrings.length > this.active.length) return this.emitChoiceError(...)
        if choice_strings.len() > self.active.len() {
            return Err(format!(
                "Can't make choices: You sent choices for {} Pokémon, but this is a {} game!",
                choice_strings.len(),
                format!("{:?}", battle.game_type).to_lowercase()
            ));
        }

        for choice_string in choice_strings {
            self.choose_single(battle, choice_string.trim())?;
        }

        // JS: return !this.choice.error;
        if !self.choice.error.is_empty() {
            return Err(self.choice.error.clone());
        }
        Ok(true)
    }

    /// One comma-separated part of a choice (the body of the JS `for` loop above).
    fn choose_single(&mut self, battle: &mut Battle, choice_string: &str) -> Result<(), String> {
        // JS: let [choiceType, data] = Utils.splitFirst(choiceString.trim(), ' ');
        let (choice_type, data) = match choice_string.split_once(char::is_whitespace) {
            Some((t, d)) => (t, d.trim()),
            None => (choice_string, ""),
        };
        if choice_type.is_empty() {
            return Err("Empty choice".to_string());
        }

        match choice_type {
            "auto" | "default" => {
                self.auto_choose(battle);
                Ok(())
            }
            "pass" | "skip" => {
                if !data.is_empty() {
                    return Err(format!("Unrecognized data after 'pass': {}", data));
                }
                if !self.choose_pass() {
                    return Err("Can't pass: this Pokémon has to act or be replaced".to_string());
                }
                Ok(())
            }
            "switch" => {
                if data.is_empty() {
                    return Err("Switch requires target".to_string());
                }
                let target: usize = data.parse().map_err(|_| "Invalid switch target".to_string())?;
                if target == 0 {
                    return Err("Invalid switch target".to_string());
                }
                self.choose_switch(target - 1) // 1-indexed in protocol
            }
            "move" => self.choose_move_from_text(battle, data),
            "team" => {
                let positions: Result<Vec<usize>, _> = data
                    .split_whitespace()
                    .map(|s| s.parse::<usize>().map(|n| n.wrapping_sub(1)))
                    .collect();
                match positions {
                    Ok(pos) => self.choose_team(pos),
                    Err(_) => Err("Invalid team positions".to_string()),
                }
            }
            "shift" => {
                if !data.is_empty() {
                    return Err(format!("Unrecognized data after 'shift': {}", data));
                }
                self.choose_shift()
            }
            _ => {
                let msg = format!("Unrecognized choice: {}", choice_string);
                self.emit_choice_error(&msg);
                Err(msg)
            }
        }
    }

    /// Parses `"<index> [+-]<target> [mega|zmove|ultra|dynamax|terastallize]"` like the JS
    /// `case 'move'` loop: trailing tokens are peeled off from the end, in any order.
    fn choose_move_from_text(&mut self, battle: &mut Battle, data: &str) -> Result<(), String> {
        let original = data;
        let conflict = || format!("Conflicting arguments for 'move': {}", original);

        let mut tokens: Vec<&str> = data.split_whitespace().collect();
        let mut target_loc: Option<i8> = None;
        let mut event: Option<&str> = None;

        while tokens.len() > 1 {
            let last = tokens[tokens.len() - 1];
            // JS: /\s(?:-|\+)?[1-3]$/ -> target location
            let digits = last.trim_start_matches(['+', '-']);
            let is_target = last.len() - digits.len() <= 1
                && digits.len() == 1
                && matches!(digits, "1" | "2" | "3");
            if is_target {
                if target_loc.is_some() {
                    return Err(conflict());
                }
                target_loc = Some(last.parse::<i8>().map_err(|_| conflict())?);
            } else {
                let ev = match last {
                    "mega" => "mega",
                    "megax" | "megay" => return Err(format!("{} not supported in this parser", last)),
                    "zmove" => "zmove",
                    "ultra" => "ultra",
                    "dynamax" | "gigantamax" | "max" => "dynamax",
                    "terastal" | "terastallize" => "terastallize",
                    _ => return Err(format!("Unknown move suffix: {}", last)),
                };
                if event.is_some() {
                    return Err(conflict());
                }
                event = Some(ev);
            }
            tokens.pop();
        }

        let move_idx: usize = tokens
            .first()
            .and_then(|t| t.parse().ok())
            .filter(|&n: &usize| n > 0)
            .ok_or_else(|| "Invalid move".to_string())?;

        let index = self.get_choice_index(false);
        let Some(Some(poke_idx)) = self.active.get(index).copied() else {
            return Err("No active Pokemon".to_string());
        };
        let Some(slot) = self.pokemon[poke_idx].move_slots.get(move_idx - 1) else {
            return Err("Invalid move index".to_string());
        };
        let move_id = slot.id.clone();
        let tera_param = if event == Some("terastallize") {
            self.pokemon[poke_idx].tera_type.clone()
        } else {
            None
        };
        self.choose_move(
            battle,
            move_id,
            target_loc,
            matches!(event, Some("mega") | Some("ultra")),
            if event == Some("zmove") { Some(String::new()) } else { None },
            if event == Some("dynamax") { Some(String::new()) } else { None },
            tera_param,
        )
    }
}
