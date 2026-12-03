import Foundation
import Testing
@testable import Fastra

@Test("4D-Formatierung erhält Tokens, Kommentarfortsetzung und Zeilenenden")
func fourDIndentationPreservesSource() throws {
    let before = "If (True:C214)\r\n  /* note C10\r\n   original 🚀 */\n $line := String:C10(\"  text  \")\rEnd if\n"
    let server = "If (True)\r\t/* note C10\r\toriginal 🚀 */\r\t$line:=String(\" text \")\rEnd if \r"
    let expected = "If (True:C214)\r\n\t/* note C10\r\n   original 🚀 */\n\t$line:=String:C10(\"  text  \")\rEnd if\n"
    let checked = try FourDIndentation.checkedText(before, proposal: server)
    let value = try #require(checked)
    #expect(value.utf8.elementsEqual(expected.utf8))
    #expect(try FourDIndentation.checkedText(before,
        proposal: server.replacingOccurrences(of: "True", with: "False")) == nil)
}


@Test("4D-Formatierung ändert sichere Abstände und schützt mehrdeutige Folgen")
func fourDFormattingChecksSpacing() throws {
    let before = [
        "  $höhe    :=    ( 1 +  2 )  \r\n",
        "  $n   +=   String:C10( 7 )\n",
        "  $plain := String( 7 )\n",
        "  [Name  With Space]field := <> value\n",
        "  $n : = 1E + 3\n",
        "  Begin SQL // query\n",
        "    select 'a  +  b'\n",
        "  End SQL\n",
    ].joined()
    let server = [
        "\t$höhe:=(1+2)", "\t$n+=String(7)", "\t$plain:=String(7)",
        "\t[Name With Space]field:=<>value", "\t$n:=1E+3",
        "Begin SQL // query", "select 'a+b'", "End SQL", "",
    ].joined(separator: "\r")
    let expected = [
        "\t$höhe:=(1+2)  \r\n",
        "\t$n+=String:C10(7)\n",
        "\t$plain:=String(7)\n",
        "\t[Name  With Space]field:= <> value\n",
        "\t$n : = 1E + 3\n",
        "  Begin SQL // query\n",
        "    select 'a  +  b'\n",
        "  End SQL\n",
    ].joined()
    let checked = try #require(try FourDIndentation.checkedText(before, proposal: server))
    #expect(checked.utf8.elementsEqual(expected.utf8))
}
