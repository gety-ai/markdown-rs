use markdown::mdast::{Node, Paragraph, Text};
use mdast_util_to_markdown::to_markdown as to;
use pretty_assertions::assert_eq;

#[test]
fn paragraph() {
    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![],
            position: None
        }))
        .unwrap(),
        "",
        "should support an empty paragraph"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("a\nb"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "a\nb\n",
        "should support a paragraph"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("  a"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "&#x20; a\n",
        "should encode spaces at the start of paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("a  "),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "a &#x20;\n",
        "should encode spaces at the end of paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("\t\ta"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "&#x9;\ta\n",
        "should encode tabs at the start of paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("a\t\t"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "a\t&#x9;\n",
        "should encode tabs at the end of paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("a  \n  b"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "a &#x20;\n&#x20; b\n",
        "should encode spaces around line endings in paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("a\t\t\n\t\tb"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "a\t&#x9;\n&#x9;\tb\n",
        "should encode spaces around line endings in paragraphs"
    );

    assert_eq!(
        to(&Node::Paragraph(Paragraph {
            children: vec![Node::Text(Text {
                value: String::from("я_я"),
                position: None
            })],
            position: None
        }))
        .unwrap(),
        "я\\_я\n",
        "should support escaping around non-ascii"
    );

    let output = to(&Node::Paragraph(Paragraph {
        children: vec![Node::Text(Text {
            value: String::from("For the purposes of Davidson’s project, however, it is assumed that we do not know in advance the ‘meanings ’ of ‘* ’ and ‘#’, and we are not defining an interpretation but, rather, constructing it as an empirical theory. The interpreter is, as it were, collecting evidence to the effect that: a is true-on-I if and only if a is true-in-the-speaker’s-language (these relativized truth predicates presuppose, as with Tarski’s definition of truth, a prior notion of truth sim- pliciter). To say that ‘* ’ (in the speaker’s language) means the same as ‘and’ (in English) is simply to say that I is correct. And note that I reveals the compositionality of the speaker’s language with respect to truth – how the truth value of a complex sentence depends on the truth values of its parts. In the interpretation of a natural language along these lines, the idea is that compositionality with respect to ‘meaning ’ will be revealed."),
            position: None
        })],
        position: None
    }))
    .unwrap();
    assert!(
        output.contains("For the purposes of Davidson’s project"),
        "should not panic when ascii escapes appear after multibyte chars"
    );
}
