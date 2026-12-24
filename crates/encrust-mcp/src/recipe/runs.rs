//! A recipe whose steps name some of the job's objects, staged as several runs of the command
//! line: the model first, then each group of steps on the plate the run before wrote, by
//! `--only` (ADR 0458).

use anyhow::{Result, bail};

use super::Recipe;

/// One step as a run takes it.
struct Step {
    /// The objects it shapes; every one when empty.
    objects: Vec<u64>,
    flags: Vec<String>,
    /// Whether it turns the plate as it stands: the command line turns a model before it models
    /// it, so what was modelled before goes in a run of its own.
    turns: bool,
}

/// Stands for the plate the run before wrote, which the server puts in its place.
pub const PREVIOUS: &str = "{previous plate}";

impl Recipe {
    /// Whether it runs as several runs: a step names some of the job's objects rather than
    /// every one, or Check's answers follow a modelling that makes pieces, which no recipe takes.
    pub fn scoped(&self) -> bool {
        let named = |objects: &[u64]| !objects.is_empty();
        let answered = self.fixes.as_ref().is_some_and(super::Fixes::asked);
        self.modelling.as_ref().is_some_and(|m| named(&m.objects))
            || self.hollow.as_ref().is_some_and(|h| named(&h.objects))
            || self.drains.as_ref().is_some_and(|d| named(&d.objects))
            || self.supports.as_ref().is_some_and(|s| named(&s.objects))
            || !self.more_modelling.is_empty()
            || !self.more_hollow.is_empty()
            || !self.more_drains.is_empty()
            || !self.more_supports.is_empty()
            || self.fixes.as_ref().is_some_and(|f| named(&f.objects))
            || self.pose.is_some() && self.pose_place() > 0
            || answered && self.makes_pieces()
    }

    /// The runs that stage this recipe, each its flags after the subcommand: one where every
    /// step shapes every object, else the model with the steps that do, then a run for each
    /// group of steps naming the same objects, in the command line's order.
    pub fn runs(&self) -> Result<Vec<Vec<String>>> {
        if !self.scoped() {
            return Ok(vec![self.flags()]);
        }
        if self.prepare || self.steps_by.is_some() {
            bail!(
                "the autopilot and a recipe prepare every object, and a step here names some \
                 (its `objects`, or points handed to the object they lie at): take those back \
                 first"
            );
        }
        let mut groups: Vec<(Vec<u64>, Vec<String>)> = Vec::new();
        for step in self.steps() {
            match groups.last_mut() {
                Some((named, together)) if *named == step.objects && !step.turns => {
                    together.extend(step.flags);
                }
                _ => groups.push((step.objects, step.flags)),
            }
        }
        let base = Recipe {
            pose: self.pose.clone().filter(|_| self.pose_place() == 0),
            modelling: None,
            more_modelling: Vec::new(),
            hollow: None,
            more_hollow: Vec::new(),
            drains: None,
            more_drains: Vec::new(),
            supports: None,
            more_supports: Vec::new(),
            fixes: None,
            ..self.clone()
        };
        let mut runs = vec![base.flags()];
        let mut groups = groups.into_iter().peekable();
        if let Some((_, flags)) = groups.next_if(|(objects, _)| objects.is_empty()) {
            runs[0].extend(flags);
        }
        for (objects, flags) in groups {
            let mut run = vec![PREVIOUS.to_owned()];
            run.extend(self.machine_flags());
            if !objects.is_empty() {
                let ids: Vec<String> = objects.iter().map(u64::to_string).collect();
                run.push(format!("--only={}", ids.join(",")));
            }
            run.extend(flags);
            runs.push(run);
        }
        if let Some(fixes) = self.fixes.as_ref().filter(|fixes| fixes.asked()) {
            runs.push(self.answers_run(fixes));
        }
        Ok(runs)
    }

    /// Check's answers on the plate the run before wrote, to the objects they name or every one
    /// (ADR 0459).
    fn answers_run(&self, fixes: &super::Fixes) -> Vec<String> {
        let mut run = vec![PREVIOUS.to_owned()];
        run.extend(self.machine_flags());
        if !fixes.objects.is_empty() {
            let ids: Vec<String> = fixes.objects.iter().map(u64::to_string).collect();
            run.push(format!("--only={}", ids.join(",")));
        }
        fixes.push_flags(&mut run);
        run
    }

    /// Whether a modelling names some objects.
    pub(super) fn models_some(&self) -> bool {
        self.modellings().any(|m| !m.objects.is_empty())
    }

    /// Whether a modelling writes a label, at a point of the model as it stood then.
    pub(super) fn labels(&self) -> bool {
        self.modellings().any(|m| m.label.is_some())
    }

    /// How many modellings run before the pose, none where it stands the whole model with the
    /// first run. A job begun before `pose_after` stood it on the pieces, last (ADR 0458).
    pub(super) fn pose_place(&self) -> usize {
        let all = self.modellings().count();
        // The autopilot and a recipe prepare in one run, and stand the pieces themselves.
        if !self.models_some() && (self.prepare || self.steps_by.is_some()) {
            return 0;
        }
        match self.pose_after {
            Some(place) => place.min(all),
            None if self.models_some() => all,
            None => 0,
        }
    }

    /// Whether the first `place` modellings spread the plate and moved no piece of it since, so
    /// that pieces turned after it are spread again.
    fn spreads_whole(&self, place: usize) -> bool {
        let whole = |m: &super::Modelling| m.objects.is_empty();
        self.modellings().take(place).all(whole) && self.modellings().take(place).any(|m| m.arrange)
    }

    /// Each step, in the command line's order.
    fn steps(&self) -> Vec<Step> {
        let step = |objects: &[u64], push: &dyn Fn(&mut Vec<String>)| {
            let mut flags = Vec::new();
            push(&mut flags);
            Step {
                objects: objects.to_vec(),
                flags,
                turns: false,
            }
        };
        let mut steps = Vec::new();
        let place = self.pose_place();
        let posed = self.pose.as_ref().filter(|_| place > 0);
        for (at, modelling) in self.modellings().enumerate() {
            steps.push(step(&modelling.objects, &|flags| {
                modelling.push_flags(flags);
            }));
            if let Some(pose) = posed.filter(|_| at + 1 == place) {
                steps.push(Step {
                    turns: true,
                    ..step(&[], &|flags| {
                        pose.push_flags(flags);
                        if self.spreads_whole(place) {
                            flags.push("--arrange".to_owned());
                        }
                    })
                });
            }
        }
        for hollow in self.hollow.iter().chain(&self.more_hollow) {
            steps.push(step(&hollow.objects, &|flags| hollow.push_flags(flags)));
        }
        for drains in self.drains.iter().chain(&self.more_drains) {
            steps.push(step(&drains.objects, &|flags| drains.push_flags(flags)));
        }
        for supports in self.supports.iter().chain(&self.more_supports) {
            steps.push(step(&supports.objects, &|flags| supports.push_flags(flags)));
        }
        steps.retain(|step| !step.flags.is_empty());
        steps
    }
}
