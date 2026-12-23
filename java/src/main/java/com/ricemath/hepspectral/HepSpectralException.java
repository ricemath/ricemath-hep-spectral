package com.ricemath.hepspectral;

/** A call that the C library rejected. It has the error kind, the argument name and the reason. */
public final class HepSpectralException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of error. */
    public enum Kind {
        /** An input value breaks a rule. */
        INVALID,
        /** An input has a wrong length or shape. */
        LENGTH,
        /** A result or a size does not fit. */
        OVERFLOW,
        /** A required pointer or callback is missing. */
        NULL_POINTER,
        /** An internal fault of the library. */
        INTERNAL
    }

    /** The error kind. */
    private final Kind kind;
    /** The name of the argument that the library rejected. */
    private final String argument;
    /** The reason that the library gave. */
    private final String reason;

    /**
     * Makes an error.
     *
     * @param kind the error kind
     * @param argument the name of the argument that broke a rule
     * @param reason the reason in plain words
     */
    public HepSpectralException(Kind kind, String argument, String reason) {
        super(argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }

    /**
     * Returns the name of the argument that broke a rule.
     *
     * @return the argument name
     */
    public String name() {
        return argument;
    }

    /**
     * Returns the reason in plain words.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    static Kind kindOf(int code) {
        return switch (code) {
            case 1 -> Kind.INVALID;
            case 2 -> Kind.LENGTH;
            case 3 -> Kind.OVERFLOW;
            case 4 -> Kind.NULL_POINTER;
            default -> Kind.INTERNAL;
        };
    }
}
