//! The tools a client sees, each one or two runs of the command line over a job's revision.

use std::sync::Arc;

use anyhow::Result;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, CancelTaskParams,
    GetPromptRequestParams, GetPromptResponse, GetTaskParams, GetTaskResult, Implementation,
    ListPromptsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, UpdateTaskParams,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};

use crate::agents::Presence;
use crate::findings::{MOST_MARKED, findings};
use crate::jobs::Jobs;
use crate::params::{
    CheckAt, ComparePoses, CreateResin, FindPrinters, FixIssues, ImportResin, JobRef, ListProfiles,
    ListRecipes, Model, PlateJobs, Render, ReportPrint, Revert, SaveRecipe, SendFile, SetDrains,
    SetHollow, SetMachine, SetPose, SetRepair, SetShape, SetSlicing, SetSupports, Start, UseRecipe,
    WriteFile, WriteTestPrint, absolute,
};
use crate::recipe::Recipe;
use crate::runner::Cli;
use crate::trace::Trace;
use crate::window::Window;

mod after;
mod asked;
mod joints;
mod library;
mod on_plate;
mod plate_edits;
mod plated;
mod points;
mod poses;
mod reply;
mod revise;
mod shown;
mod tasked;
mod written;

use reply::{answer, not_applied, reported, revised_with};

const INSTRUCTIONS: &str = include_str!("instructions.md");

/// The server: the command line it drives, where its jobs are kept and where its calls are
/// traced.
#[derive(Debug, Clone)]
pub struct Server {
    cli: Cli,
    jobs: Jobs,
    trace: Trace,
    window: Window,
    presence: Presence,
    tasks: tasked::Tasks,
    tool_router: ToolRouter<Self>,
}

type Failed = rmcp::ErrorData;
type Answer = Result<CallToolResult, rmcp::ErrorData>;
type Context = RequestContext<RoleServer>;

#[tool_router]
impl Server {
    pub fn new(cli: Cli, jobs: Jobs, (trace, window, presence): (Trace, Window, Presence)) -> Self {
        Self {
            cli,
            jobs,
            trace,
            window,
            presence,
            tasks: tasked::Tasks::default(),
            tool_router: Self::portable_tools(),
        }
    }

    /// The tools, each schema in the subset every local client reads (`crate::schema`).
    fn portable_tools() -> ToolRouter<Self> {
        let mut tools = Self::tool_router();
        for route in tools.map.values_mut() {
            route.attr.input_schema = Arc::new(crate::schema::portable(&route.attr.input_schema));
        }
        tools
    }

    /// Refuses a call naming a field its tool has not.
    fn check_fields(&self, request: &CallToolRequestParams) -> Result<(), String> {
        let tool = self.tool_router.map.get(&request.name);
        let (Some(tool), Some(arguments)) = (tool, &request.arguments) else {
            return Ok(());
        };
        crate::schema::check_fields(arguments, &tool.attr.input_schema)
    }

    /// The printers, the user's resins and the support profiles there are to choose from.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn list_profiles(
        &self,
        Parameters(list): Parameters<ListProfiles>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.profiles(list, &ctx).await))
    }

    /// Takes in the user's resin from a file that printed well with it, another slicer's
    /// export or a resin TOML, as one of their own profiles; answers with its id.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn import_resin(
        &self,
        Parameters(import): Parameters<ImportResin>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.import(import, &ctx).await))
    }

    /// Makes the user's resin from the numbers on its bottle or its maker's page, set up on
    /// one printer; answers with its id and what the printer advises against.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn create_resin(
        &self,
        Parameters(create): Parameters<CreateResin>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.new_resin(create, &ctx).await))
    }

    /// Writes one of the project's test prints as an STL, to prepare and print like any model:
    /// the exposure check tells whether a resin's exposure is right.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn write_test_print(
        &self,
        Parameters(write): Parameters<WriteTestPrint>,
        ctx: Context,
    ) -> Answer {
        let written = async {
            absolute(&write.folder, "the folder")?;
            let args = [
                "test-print".into(),
                write.print.name().into(),
                format!("--output={}", write.folder.display()),
            ];
            let outcome = self.watched(&args, &ctx).await?;
            Ok(reported(&outcome, outcome.report.clone()))
        };
        Ok(answer(written.await))
    }

    /// The recipes a job can be prepared by, built-in and the user's, each with its steps as
    /// TOML: the autopilot `prepare`, `miniatures`, `fix-issues` and the user's own.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn list_recipes(&self, _: Parameters<ListRecipes>, ctx: Context) -> Answer {
        Ok(answer(self.recipes(&ctx).await))
    }

    /// Prepares the job by another recipe — one fitting what the print is for — and checks it.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn use_recipe(&self, Parameters(set): Parameters<UseRecipe>, ctx: Context) -> Answer {
        let edited = self.edit(&set.job, &ctx, |recipe| {
            recipe.prepare |= set.recipe.is_none();
            recipe.steps_by = set.recipe;
            None
        });
        Ok(answer(edited.await))
    }

    /// Keeps a job's way of preparing, or one the user described, as their own recipe the window
    /// runs as Prepare for print; answers with its id, or why it would not run.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn save_recipe(&self, Parameters(save): Parameters<SaveRecipe>, ctx: Context) -> Answer {
        Ok(answer(self.keep_recipe(save, &ctx).await))
    }

    /// What a model file is: its size, shells, holes, defects, and what a repair would do.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn inspect_model(&self, Parameters(model): Parameters<Model>, ctx: Context) -> Answer {
        Ok(answer(self.inspect(model, &ctx).await))
    }

    /// Starts a model, or a project the window saved, on the printer and resin the user named —
    /// ask, never choose — and checks it; `prepare: true` only when they ask to prepare it.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn start_job(&self, Parameters(start): Parameters<Start>, ctx: Context) -> Answer {
        Ok(answer(self.start(start, &ctx).await))
    }

    /// Sets how the model stands — the search, a `pick` of it or each piece's own in `picks`, or
    /// a turn — and checks it; a new pose drops the points given by hand and stands supports anew.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_pose(&self, Parameters(set): Parameters<SetPose>, ctx: Context) -> Answer {
        let mut pose = set.pose;
        let edited = self.edit_on_latest(&set.job, &ctx, |recipe, latest| {
            if let Some(pose) = pose.as_mut() {
                self.seat_keep_clear(pose, latest)?;
            }
            Ok(poses::turned(recipe, pose))
        });
        Ok(answer(Box::pin(edited).await))
    }

    /// The search's best ways to stand each object, each drawn with what it prints, `top_contacts`
    /// being marks on faces looking up; `set_pose` with `pick`, or `picks` per object, takes them.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn compare_poses(
        &self,
        Parameters(compare): Parameters<ComparePoses>,
        ctx: Context,
    ) -> Answer {
        Ok(self
            .poses(compare, &ctx)
            .await
            .unwrap_or_else(|error| answer(Err(error))))
    }

    /// Sets the model's cavity and infill, or none — for a large, thick solid, a 2 mm wall
    /// typical — and checks for resin left trapped.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_hollow(&self, Parameters(set): Parameters<SetHollow>, ctx: Context) -> Answer {
        let edited = self.edit_on_latest(&set.job, &ctx, |recipe, latest| {
            let report = self.jobs.report(latest).ok();
            points::ask_by_object(recipe, set.hollow, report.as_ref(), Recipe::ask_hollow)
        });
        Ok(answer(Box::pin(edited).await))
    }

    /// Sets the holes that let resin out of the cavity, and checks what stays trapped; `render`
    /// with `bottom` shows them.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_drains(&self, Parameters(set): Parameters<SetDrains>, ctx: Context) -> Answer {
        let edited = self.edit_on_latest(&set.job, &ctx, |recipe, latest| {
            let report = self.jobs.report(latest).ok();
            points::ask_by_object(recipe, set.drains, report.as_ref(), Recipe::ask_drains)
        });
        Ok(answer(Box::pin(edited).await))
    }

    /// Sets the supports the model stands on, `cavity` for a hollow one, and checks what is left
    /// hanging.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_supports(&self, Parameters(set): Parameters<SetSupports>, ctx: Context) -> Answer {
        let edited = self.edit_on_latest(&set.job, &ctx, |recipe, latest| {
            let report = self.jobs.report(latest).ok();
            points::ask_by_object(recipe, set.supports, report.as_ref(), Recipe::ask_supports)
        });
        Ok(answer(Box::pin(edited).await))
    }

    /// Moves the job to the printer and resin the user names, and checks it there; ask the
    /// user for both, never choose them.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_machine(&self, Parameters(set): Parameters<SetMachine>, ctx: Context) -> Answer {
        let named = revise::machine_of(Some(set.printer), Some(set.resin));
        let edited = async {
            let (printer, resin) = named?;
            self.edit(&set.job, &ctx, |recipe| {
                (recipe.printer, recipe.resin) = (printer, resin);
                None
            })
            .await
        };
        Ok(answer(edited.await))
    }

    /// Answers what the check finds as Check's Fix all does — a support under each island, a
    /// vent in each suction cup, supports under each weak neck — and checks the result.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn fix_issues(&self, Parameters(set): Parameters<FixIssues>, ctx: Context) -> Answer {
        let edited = self.edit(&set.job, &ctx, |recipe| {
            recipe.fixes = set.fixes;
            None
        });
        Ok(answer(edited.await))
    }

    /// Sets the model's size and the modelling done to it — combined with others, labelled,
    /// cut with a joint, split, a part cut off, copied, a mirrored copy or a grid of copies laid
    /// as the window lays them — and a texture pressed in; checks the result.
    /// `models[].joint` says what of a cut's joint is not as asked, and the sizes that fit;
    /// `models[].parts_cut` which loops cut nothing and how many seams were left plain, and on
    /// the first part `loops`, each to give back in `parts.loops` with an `own_joint`.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_shape(&self, Parameters(set): Parameters<SetShape>, ctx: Context) -> Answer {
        let edited = self.edit(&set.job, &ctx, |recipe| {
            recipe.ask_modelling(set.modelling);
            recipe.relief = set.relief;
            None
        });
        Ok(answer(edited.await))
    }

    /// Sets the repair the model gets and the faces and shells changed by hand, by the numbers
    /// `inspect_model` gives; checks the result.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_repair(&self, Parameters(set): Parameters<SetRepair>, ctx: Context) -> Answer {
        let edited = self.edit(&set.job, &ctx, |recipe| {
            recipe.repair = set.repair;
            recipe.mend = set.mend;
            None
        });
        Ok(answer(edited.await))
    }

    /// Sets the layers and masks, and `print`'s exposure, motion and waits — only numbers the
    /// user or the resin's maker gave, never guessed; checks the result.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn set_slicing(&self, Parameters(set): Parameters<SetSlicing>, ctx: Context) -> Answer {
        let edited = self.edit(&set.job, &ctx, |recipe| {
            recipe.slicing = set.slicing;
            None
        });
        Ok(answer(edited.await))
    }

    /// Checks a revision as it would print: islands, peel, suction cups, trapped resin, fit,
    /// time and resin.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn check(&self, Parameters(at): Parameters<CheckAt>, ctx: Context) -> Answer {
        let checked = async {
            let revision = self.jobs.open(&at.job, at.revision)?;
            let against = self
                .jobs
                .against(&revision.job, revision.number.checked_sub(1));
            let outcome = self.estimate(&revision, &against, &ctx).await?;
            Ok(revised_with(&revision, &outcome, None, at.every_risk))
        };
        Ok(answer(checked.await))
    }

    /// Makes an earlier revision the latest again, as a new revision, and checks it.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn revert(&self, Parameters(revert): Parameters<Revert>, ctx: Context) -> Answer {
        let reverted = async {
            let lock = self.jobs.lock(&revert.job);
            let _held = lock.lock().await;
            let old = self.jobs.open(&revert.job, Some(revert.revision))?;
            let latest = self.jobs.open(&revert.job, None)?;
            let against = self.jobs.against(&revert.job, Some(latest.number));
            let (outcome, steps, plate) = self.checked(&old.recipe, &against, &ctx).await?;
            if !outcome.reported() {
                return Ok(not_applied(Some(&latest), &outcome));
            }
            let kept = (old.recipe, steps);
            let revision = self.jobs.commit(&revert.job, kept, &outcome.report)?;
            self.keep_plate(&revision, plate);
            Ok(self.kept(&revision, &outcome, None).await)
        };
        Ok(answer(reverted.await))
    }

    /// Writes a revision's printer file once the user named their printer and resin, or its
    /// models as a `.3mf` or `.stl`; refused while its check names defects, unless accepted.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = true,
        open_world_hint = false
    ))]
    async fn write_file(&self, Parameters(write): Parameters<WriteFile>, ctx: Context) -> Answer {
        Ok(answer(self.write(write, &ctx).await))
    }

    /// Lays two jobs or more on one plate, each as its latest revision stands, spread apart,
    /// and checks it; with `output` writes it as one printer file.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn plate_jobs(&self, Parameters(laid): Parameters<PlateJobs>, ctx: Context) -> Answer {
        Ok(answer(self.laid_together(laid, &ctx).await))
    }

    /// Draws a revision as it would be built — supports, drain holes and all — from the sides
    /// asked, with the check's findings marked, as PNG pictures.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn render(&self, Parameters(render): Parameters<Render>, ctx: Context) -> Answer {
        Ok(self
            .pictures(render, &ctx)
            .await
            .unwrap_or_else(|error| answer(Err(error))))
    }

    /// What a print of the job did, as the user saw it: each symptom's likely causes, likeliest
    /// first, read against the check of the revision printed, each with the edit to try.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn report_print(
        &self,
        Parameters(print): Parameters<ReportPrint>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.after_print(print, &ctx).await))
    }

    /// Shows a revision on a plate of its own in the user's Encrust window, started if closed, when
    /// they ask to see or adjust it; a followed window's changes and undos reach your next step.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn show_in_window(&self, Parameters(at): Parameters<JobRef>, _: Context) -> Answer {
        Ok(answer(self.shown(at).await))
    }

    /// Finds the printers on the local network that answer, each with its address, for
    /// `send_to_printer`; ask the user for an address only when none answers.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn find_printers(
        &self,
        Parameters(find): Parameters<FindPrinters>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.discovered(find, &ctx).await))
    }

    /// Sends a written file to a printer on the local network only when the user asks; `start`
    /// only when they ask to start and say the vat is filled and the plate and film are clear.
    #[tool(annotations(
        read_only_hint = false,
        destructive_hint = true,
        open_world_hint = true
    ))]
    async fn send_to_printer(
        &self,
        Parameters(send): Parameters<SendFile>,
        ctx: Context,
    ) -> Answer {
        Ok(answer(self.send(send, &ctx).await))
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "rmcp's tool_handler expands to it"
)]
#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: Context,
    ) -> Result<CallToolResponse, rmcp::ErrorData> {
        if let Err(why) = self.check_fields(&request) {
            return Ok(answer(Err(anyhow::Error::msg(why))).into());
        }
        if tasked::as_task(&request, &context) {
            return Ok(self.tasked(request, &context));
        }
        self.called(request, context).await
    }

    async fn get_task(&self, asked: GetTaskParams, _: Context) -> Result<GetTaskResult, Failed> {
        Ok(GetTaskResult::new(self.tasks.get_task(&asked.task_id)?))
    }

    async fn update_task(&self, asked: UpdateTaskParams, _: Context) -> Result<(), Failed> {
        self.tasks
            .update_task(&asked.task_id, asked.input_responses)
    }

    async fn cancel_task(&self, asked: CancelTaskParams, _: Context) -> Result<(), Failed> {
        self.tasks.cancel_task(&asked.task_id)
    }

    async fn list_prompts(
        &self,
        _: Option<PaginatedRequestParams>,
        _: Context,
    ) -> Result<ListPromptsResult, rmcp::ErrorData> {
        Ok(ListPromptsResult::with_all_items(crate::prompts::list()))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _: Context,
    ) -> Result<GetPromptResponse, rmcp::ErrorData> {
        crate::prompts::get(&request.name, request.arguments.as_ref()).map(Into::into)
    }

    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_prompts()
            .enable_tasks()
            .build();
        ServerConfig::new(capabilities)
            .with_server_info(Implementation::new("encrust", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

#[cfg(test)]
mod tests {
    use super::{INSTRUCTIONS, Server};

    #[test]
    fn every_field_an_error_is_said_in_is_one_a_tool_takes() {
        let tools = Server::portable_tools().list_all();
        let schemas = serde_json::to_string(&tools).expect("the tools serialise");
        for (flag, field) in crate::fields::FIELDS {
            for name in field.split('.') {
                assert!(
                    schemas.contains(&format!("\"{name}\":")),
                    "--{flag} is said as {field}, and no tool takes {name}"
                );
            }
        }
    }

    #[test]
    fn every_tool_schema_is_in_the_subset_every_client_reads() {
        for tool in Server::portable_tools().list_all() {
            let schema = serde_json::to_string(&tool.input_schema).expect("a schema serialises");
            for refused in [
                "$ref",
                "$defs",
                "anyOf",
                "oneOf",
                "\"const\"",
                "\"null\"",
                "uint",
            ] {
                assert!(
                    !schema.contains(refused),
                    "{}'s schema holds {refused}: {schema}",
                    tool.name
                );
            }
        }
    }

    #[test]
    fn the_instructions_fit_what_a_client_keeps() {
        // A client was seen cutting a server's instructions at about 4 KB; what is past the cut
        // never reaches the model, so a tool's own rules go in its description.
        const MOST_BYTES: usize = 3500;
        assert!(
            INSTRUCTIONS.len() <= MOST_BYTES,
            "instructions are {} bytes, expected at most {MOST_BYTES}",
            INSTRUCTIONS.len()
        );
    }
}
