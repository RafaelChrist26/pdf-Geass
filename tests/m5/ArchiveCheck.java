import java.io.File;
import org.apache.pdfbox.preflight.parser.PreflightParser;
class ArchiveCheck {
    public static void main(String[] args) throws Exception {
        var result = PreflightParser.validate(new File(args[0]));
        if (!result.isValid()) {
            for (var e : result.getErrorsList()) System.err.println(e.getErrorCode()+" "+e.getDetails());
            System.exit(1);
        }
        System.out.println("PASS: Apache PDFBox Preflight, PDF/A-1b");
    }
}
