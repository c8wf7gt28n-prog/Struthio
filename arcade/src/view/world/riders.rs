//! The riders, and what is there when one is not riding.
use super::*;

/// A rider to draw: whose colours, how it stands, where, and in what ink.
#[derive(Clone, Copy)]
pub(super) struct Mount {
    pub livery: Livery,
    pub pose: Pose,
    pub at: Position,
    pub facing: i64,
    pub ink: Stamp,
}

impl World {
    /// Whatever stands where a rider is not riding: an egg, a fallen rider's
    /// egg rocking, the shimmer of an arrival.
    pub(super) fn draw_props(
        &self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
    ) {
        for actor in &state.actors {
            let Some(at) = shot.places.actor(actor.id) else { continue };
            for cell in shot.cells(at) {
                let corner = (cell.left, cell.top);
                for prop in self.props.shown_for(actor, corner, state.tick) {
                    prop.draw(frame);
                }
            }
        }
    }

    /// The rivals in the saddle.
    pub(super) fn draw_rivals(
        &self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
    ) {
        for actor in &state.actors {
            let pose = self.past.gait.pose(actor.id);
            let at = shot.places.actor(actor.id);
            let Some((pose, at)) = pose.zip(at) else { continue };
            let (livery, facing) = (Livery::of(actor.class), actor.facing);
            let ink = Stamp::OVER;
            self.draw_rider(
                frame,
                Mount { livery, pose, at, facing, ink },
                shot,
            );
        }
    }

    pub(super) fn draw_rider(
        &self,
        frame: &mut Surface,
        mount: Mount,
        shot: &Shot,
    ) {
        let side = Side::of(mount.facing);
        let picture = self.riders.picture(mount.livery, mount.pose);
        for cell in shot.cells(mount.at) {
            picture.draw(frame, cell.standing(), side, mount.ink);
        }
    }
}
