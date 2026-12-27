package io.wintapo.tv;

// Navigation is shared by TV Back, legacy phone Back and Android 13+ gestures.
enum Screen {
    FORM, CODE, LIST, VIDEO, WAIT;

    Screen parent(boolean demo,boolean phone) {
        if(this==CODE || (this==LIST && demo && phone)) return FORM;
        if(this==VIDEO) return demo && !phone ? FORM : LIST;
        return null;
    }

    boolean mayPlay(boolean foreground,boolean paused,boolean validSurface) {
        return this==VIDEO && foreground && !paused && validSurface;
    }
}
