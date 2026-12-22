package com.ricemath.dynamics;

/** Error of the library. It holds the error kind and the fields of the error detail of the C library. */
public final class DynamicsException extends RuntimeException {
    /** Serial version. */
    private static final long serialVersionUID = 1L;
    /** Bit of the set mask: EXPECTED. */
    private static final int EXPECTED = 1;
    /** Bit of the set mask: FOUND. */
    private static final int FOUND = 2;
    /** Bit of the set mask: INDEX. */
    private static final int INDEX = 4;
    /** Bit of the set mask: EXPECTED_VALUE. */
    private static final int EXPECTED_VALUE = 8;
    /** Bit of the set mask: FOUND_VALUE. */
    private static final int FOUND_VALUE = 16;

    /** The kind value of the error. */
    private final ErrorKind kind;
    /** The position value of the error. */
    private final int position;
    /** The argumentCode value of the error. */
    private final int argumentCode;
    /** The set value of the error. */
    private final int set;
    /** The expected value of the error. */
    private final long expected;
    /** The found value of the error. */
    private final long found;
    /** The index value of the error. */
    private final long index;
    /** The expectedValue value of the error. */
    private final double expectedValue;
    /** The foundValue value of the error. */
    private final double foundValue;
    /** The field value of the error. */
    private final String field;
    /** The reason value of the error. */
    private final String reason;

    /**
     * Makes an error from the fields of the C error detail.
     *
     * @param kind the error kind
     * @param position zero-based position of the parameter, or -1 when none applies
     * @param argumentCode the code of the C argument
     * @param set bit mask of the fields that are set
     * @param expected the expected count
     * @param found the count found
     * @param index the index of the value
     * @param expectedValue the expected value
     * @param foundValue the value found
     * @param field the name of the field
     * @param reason the reason text
     */
    public DynamicsException(ErrorKind kind, int position, int argumentCode, int set, long expected, long found,
            long index, double expectedValue, double foundValue, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.argumentCode = argumentCode;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    /**
     * Makes an error that has a kind and a text only.
     *
     * @param kind the error kind
     * @param field the name of the argument, or an empty text
     * @param reason the reason text
     */
    public DynamicsException(ErrorKind kind, String field, String reason) {
        this(kind, -1, 0, 0, 0, 0, 0, 0, 0, field, reason);
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the parameter.
     *
     * @return the position, or -1 when none applies
     */
    public int position() {
        return position;
    }

    /**
     * Returns the code of the C argument.
     *
     * @return the code of the argument
     */
    public int argumentCode() {
        return argumentCode;
    }

    /**
     * Returns the expected count.
     *
     * @return the count; read it only when {@link #hasExpected()} is true
     */
    public long expected() {
        return expected;
    }

    /**
     * Returns the count found.
     *
     * @return the count; read it only when {@link #hasFound()} is true
     */
    public long found() {
        return found;
    }

    /**
     * Returns the index of the bad value.
     *
     * @return the index; read it only when {@link #hasIndex()} is true
     */
    public long index() {
        return index;
    }

    /**
     * Returns the expected value.
     *
     * @return the value; read it only when {@link #hasExpectedValue()} is true
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the value found.
     *
     * @return the value; read it only when {@link #hasFoundValue()} is true
     */
    public double foundValue() {
        return foundValue;
    }

    /**
     * Returns the name of the field that the error is about.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason text.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Tells if the expected count is set.
     *
     * @return true when set
     */
    public boolean hasExpected() {
        return (set & EXPECTED) != 0;
    }

    /**
     * Tells if the count found is set.
     *
     * @return true when set
     */
    public boolean hasFound() {
        return (set & FOUND) != 0;
    }

    /**
     * Tells if the index is set.
     *
     * @return true when set
     */
    public boolean hasIndex() {
        return (set & INDEX) != 0;
    }

    /**
     * Tells if the expected value is set.
     *
     * @return true when set
     */
    public boolean hasExpectedValue() {
        return (set & EXPECTED_VALUE) != 0;
    }

    /**
     * Tells if the value found is set.
     *
     * @return true when set
     */
    public boolean hasFoundValue() {
        return (set & FOUND_VALUE) != 0;
    }
}
