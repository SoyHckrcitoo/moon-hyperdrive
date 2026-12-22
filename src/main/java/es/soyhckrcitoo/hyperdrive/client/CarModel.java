package es.soyhckrcitoo.hyperdrive.client;

import es.soyhckrcitoo.hyperdrive.CarEntity;
import net.minecraft.client.model.*;
import net.minecraft.client.render.VertexConsumer;
import net.minecraft.client.render.entity.model.EntityModel;
import net.minecraft.client.util.math.MatrixStack;

/** Original blocky hypercar: low body, cabin, spoiler, spinning/steering wheels. */
public class CarModel extends EntityModel<CarEntity> {
    private final ModelPart root, hood, wheelFL, wheelFR, wheelRL, wheelRR;
    public CarModel(ModelPart root) {
        this.root = root;
        this.hood = root.getChild("hood");
        this.wheelFL = root.getChild("wheel_fl"); this.wheelFR = root.getChild("wheel_fr");
        this.wheelRL = root.getChild("wheel_rl"); this.wheelRR = root.getChild("wheel_rr");
    }
    public static TexturedModelData getTexturedModelData() {
        ModelData data = new ModelData();
        ModelPartData root = data.getRoot();
        root.addChild("body", ModelPartBuilder.create().uv(0, 0).cuboid(-11, 15, -17, 22, 6, 34), ModelTransform.NONE);
        root.addChild("nose", ModelPartBuilder.create().uv(0, 40).cuboid(-10, 17, -20, 20, 4, 4), ModelTransform.NONE);
        root.addChild("hood", ModelPartBuilder.create().uv(0, 48).cuboid(-9, 14, -17, 18, 2, 12), ModelTransform.pivot(0, 14, -5));
        root.addChild("cabin", ModelPartBuilder.create().uv(32, 0).cuboid(-8, 9, -4, 16, 6, 14), ModelTransform.NONE);
        root.addChild("spoiler", ModelPartBuilder.create().uv(32, 24).cuboid(-12, 10, 15, 24, 2, 5), ModelTransform.NONE);
        root.addChild("spoiler_leg_l", ModelPartBuilder.create().uv(32, 32).cuboid(-9, 12, 16, 2, 4, 2), ModelTransform.NONE);
        root.addChild("spoiler_leg_r", ModelPartBuilder.create().uv(32, 32).cuboid(7, 12, 16, 2, 4, 2), ModelTransform.NONE);
        root.addChild("headlight_l", ModelPartBuilder.create().uv(48, 48).cuboid(-9, 17, -21, 5, 2, 1), ModelTransform.NONE);
        root.addChild("headlight_r", ModelPartBuilder.create().uv(48, 48).cuboid(4, 17, -21, 5, 2, 1), ModelTransform.NONE);
        root.addChild("taillight", ModelPartBuilder.create().uv(48, 52).cuboid(-9, 16, 17, 18, 2, 1), ModelTransform.NONE);
        root.addChild("wheel_fl", wheel(), ModelTransform.pivot(-11, 20, -11));
        root.addChild("wheel_fr", wheel(), ModelTransform.pivot(11, 20, -11));
        root.addChild("wheel_rl", wheel(), ModelTransform.pivot(-11, 20, 11));
        root.addChild("wheel_rr", wheel(), ModelTransform.pivot(11, 20, 11));
        return TexturedModelData.of(data, 64, 64);
    }
    private static ModelPartBuilder wheel() {
        return ModelPartBuilder.create().uv(40, 40).cuboid(-2, -4, -4, 4, 8, 8);
    }
    @Override public void setAngles(CarEntity car, float limbAngle, float limbDistance, float animationProgress, float headYaw, float headPitch) {
        float spin = car.wheelRotation;
        this.wheelFL.pitch = spin; this.wheelFR.pitch = spin;
        this.wheelRL.pitch = spin; this.wheelRR.pitch = spin;
        this.wheelFL.yaw = car.steering * 0.5f; this.wheelFR.yaw = car.steering * 0.5f;
        this.hood.pitch = -car.damageStage() * 0.07f;
    }
    @Override public void render(MatrixStack matrices, VertexConsumer vertices, int light, int overlay, float red, float green, float blue, float alpha) {
        this.root.render(matrices, vertices, light, overlay, red, green, blue, alpha);
    }
}
