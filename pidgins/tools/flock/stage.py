"""The stage a bird is photographed on: Blender, its lights and its camera."""
import math

import bpy
import numpy as np

import model


def material(name, rough, sheen=0.0, sub=0.0, coat=0.0, emit=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    b = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
    c = t.nodes.new("ShaderNodeVertexColor")
    c.layer_name = "ink"
    t.links.new(c.outputs[0], b.inputs["Base Color"])
    b.inputs["Roughness"].default_value = rough
    b.inputs["Sheen Weight"].default_value = sheen
    b.inputs["Sheen Roughness"].default_value = 0.4
    b.inputs["Coat Weight"].default_value = coat
    b.inputs["Coat Roughness"].default_value = 0.08
    b.inputs["Specular IOR Level"].default_value = 0.25
    if sub:
        b.inputs["Subsurface Weight"].default_value = sub
        b.inputs["Subsurface Radius"].default_value = (0.12, 0.07, 0.05)
        b.inputs["Subsurface Scale"].default_value = 0.5
    if emit:
        b.inputs["Emission Color"].default_value = (1, 1, 1, 1)
        b.inputs["Emission Strength"].default_value = emit
    return m


class Stage:
    def __init__(self, size=512, samples=48, width=4.6):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        s = self.scene = bpy.context.scene
        s.render.engine = "CYCLES"
        s.cycles.device = "CPU"
        s.cycles.samples = samples
        s.cycles.use_denoising = True
        s.cycles.max_bounces = 4
        s.cycles.use_adaptive_sampling = True
        s.render.film_transparent = True
        s.render.resolution_x = s.render.resolution_y = size
        s.render.image_settings.file_format = "PNG"
        s.render.image_settings.color_mode = "RGBA"
        s.view_settings.view_transform = "Standard"
        s.render.use_persistent_data = True
        w = bpy.data.worlds.new("air")
        s.world = w
        w.use_nodes = True
        bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
        bg.inputs[0].default_value = (0.62, 0.74, 1.0, 1)
        bg.inputs[1].default_value = 0.48
        self.lamp("key", (5.2, -2.2, 5.6), 3.3, (1.0, 0.91, 0.76), 20)
        self.lamp("fill", (1.5, -5.0, 0.6), 0.8, (0.80, 0.88, 1.0), 60)
        self.lamp("rim", (-4.2, 4.2, 4.5), 5.0, (1.0, 0.80, 0.50), 14)
        cam = bpy.data.cameras.new("eye")
        cam.type = "ORTHO"
        cam.ortho_scale = width
        self.cam = bpy.data.objects.new("eye", cam)
        s.collection.objects.link(self.cam)
        s.camera = self.cam
        self.aim(math.radians(-52), math.radians(4))
        self.stuff = dict(
            feathers=material("feathers", 0.75, sheen=0.35, sub=0.15),
            cloth=material("cloth", 0.62, sheen=0.3),
            horn=material("horn", 0.38, sub=0.12, coat=0.15),
            eye=material("eye", 0.12, coat=1.0),
            shine=material("shine", 0.5, emit=1.2),
            mouth=material("mouth", 0.45, sub=0.1),
        )
        self.objects = []

    def lamp(self, name, at, power, color, soft):
        from mathutils import Vector
        d = bpy.data.lights.new(name, "SUN")
        d.energy, d.color, d.angle = power, color, math.radians(soft)
        o = bpy.data.objects.new(name, d)
        o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()
        self.scene.collection.objects.link(o)

    def aim(self, yaw, pitch, centre=(0, 0, 0)):
        """Look at the bird from `yaw` off its bow, a little from above."""
        from mathutils import Vector
        d = Vector((math.cos(yaw) * math.cos(pitch), math.sin(yaw) * math.cos(pitch), math.sin(pitch)))
        self.cam.location = Vector(centre) + d * 12
        self.cam.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()

    def set(self, bird):
        for o in self.objects:
            me = o.data
            bpy.data.objects.remove(o)
            bpy.data.meshes.remove(me)
        self.objects = []
        for name, mat in self.stuff.items():
            soup = getattr(bird, name)
            if not soup.n:
                continue
            v, f = np.concatenate(soup.verts), np.concatenate(soup.faces)
            n = np.concatenate(soup.normals)
            # Wind every face the way its surface faces.
            flat = np.cross(v[f[:, 2]] - v[f[:, 0]], v[f[:, 3]] - v[f[:, 1]])
            away = (flat * n[f].sum(1)).sum(1) < 0
            f[away] = f[away][:, ::-1]
            me = bpy.data.meshes.new(name)
            me.vertices.add(len(v))
            me.vertices.foreach_set("co", v.astype(np.float32).ravel())
            me.loops.add(f.size)
            me.loops.foreach_set("vertex_index", f.astype(np.int32).ravel())
            me.polygons.add(len(f))
            me.polygons.foreach_set("loop_start", np.arange(0, f.size, 4, dtype=np.int32))
            me.polygons.foreach_set("use_smooth", np.ones(len(f), bool))
            me.update(calc_edges=True)
            ink = me.color_attributes.new("ink", "FLOAT_COLOR", "POINT")
            c = np.clip(np.concatenate(soup.colors), 0, 1)
            ink.data.foreach_set("color", np.concatenate([c, np.ones((len(c), 1))], 1).astype(np.float32).ravel())
            if np.abs(n).sum() > 0:
                me.normals_split_custom_set_from_vertices(n.astype(np.float32))
            me.materials.append(mat)
            o = bpy.data.objects.new(name, me)
            self.scene.collection.objects.link(o)
            self.objects.append(o)

    def shoot(self, bird, path):
        self.set(bird)
        self.scene.render.filepath = path
        bpy.ops.render.render(write_still=True)


__all__ = ["Stage", "model"]
