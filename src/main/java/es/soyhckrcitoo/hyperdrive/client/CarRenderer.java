package es.soyhckrcitoo.hyperdrive.client;

import es.soyhckrcitoo.hyperdrive.CarEntity;
import es.soyhckrcitoo.hyperdrive.MoonHyperDrive;
import net.minecraft.client.render.entity.EntityRendererFactory;
import net.minecraft.client.render.entity.LivingEntityRenderer;
import net.minecraft.client.util.math.MatrixStack;
import net.minecraft.util.Identifier;

public class CarRenderer extends LivingEntityRenderer<CarEntity, CarModel> {
    private static final String[] NAMES = {"white","orange","magenta","light_blue","yellow","lime","pink","gray",
        "light_gray","cyan","purple","blue","brown","green","red","black","moon_purple"};
    private static final int[] RGB = {0xF9FFFE,0xF9801D,0xC74EBD,0x3AB3DA,0xFED83D,0x80C71F,0xF38BAA,0x474F52,
        0x9D9D97,0x169C9C,0x8932B8,0x3C44AA,0x835432,0x5E7C16,0xB02E26,0x1D1D21,0x7B2FF7};
    public CarRenderer(EntityRendererFactory.Context ctx) {
        super(ctx, new CarModel(CarModel.getTexturedModelData().createModel()), 1.1f);
    }
    @Override public Identifier getTexture(CarEntity car) {
        int paint = car.paint(), best = 16;
        long bestDist = Long.MAX_VALUE;
        for (int i = 0; i < RGB.length; i++) {
            int dr = ((paint >> 16) & 0xFF) - ((RGB[i] >> 16) & 0xFF);
            int dg = ((paint >> 8) & 0xFF) - ((RGB[i] >> 8) & 0xFF);
            int db = (paint & 0xFF) - (RGB[i] & 0xFF);
            long d = (long) dr * dr + (long) dg * dg + (long) db * db;
            if (d < bestDist) { bestDist = d; best = i; }
        }
        // Damage darkening is shown by smoke/fire/hood; texture picks nearest paint.
        return new Identifier(MoonHyperDrive.MOD_ID, "textures/entity/car_" + NAMES[best] + ".png");
    }
    @Override public void render(CarEntity car, float yaw, float tickDelta, MatrixStack matrices,
                                 net.minecraft.client.render.VertexConsumerProvider vertexConsumers, int light) {
        matrices.push();
        float w = switch (car.carType()) { case LYKAN -> 1.12f; case REVUELTO -> 1.08f; default -> 1.0f; };
        float h = car.carType().name().equals("LYKAN") ? 0.92f : 1.0f;
        matrices.scale(w, h, 1.05f);
        super.render(car, yaw, tickDelta, matrices, vertexConsumers, light);
        matrices.pop();
    }
    @Override protected boolean hasLabel(CarEntity car) { return false; }
}
