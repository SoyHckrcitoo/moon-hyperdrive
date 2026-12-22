package es.soyhckrcitoo.hyperdrive.client;

import es.soyhckrcitoo.hyperdrive.MoonHyperDrive;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.EntityRendererRegistry;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import net.minecraft.text.Text;
import org.lwjgl.glfw.GLFW;

/**
 * MoonLight: shader-look lighting with zero shader cost.
 * Cycles gamma (brightness) only; no post-processing, no FPS hit.
 */
public class MoonHyperDriveClient implements ClientModInitializer {
    private static final double[] LEVELS = {0.5, 1.0, 1.6, 2.4};
    private int level = 1;
    @Override public void onInitializeClient() {
        EntityRendererRegistry.register(MoonHyperDrive.CAR, CarRenderer::new);
        KeyBinding key = KeyBindingHelper.registerKeyBinding(new KeyBinding(
            "key.moonhyperdrive.moonlight", InputUtil.Type.KEYSYM, GLFW.GLFW_KEY_L, "category.moonhyperdrive"));
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (key.wasPressed()) {
                level = (level + 1) % LEVELS.length;
                client.options.getGamma().setValue(LEVELS[level]);
                if (client.player != null)
                    client.player.sendMessage(Text.translatable("msg.moonhyperdrive.moonlight", level), true);
            }
        });
    }
}
